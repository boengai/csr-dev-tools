//! What each thing the visitor does changes, apart from the drawing.

use std::cell::{Cell, RefCell};

use super::*;

/// Runs `body` in the body of a Tool, which is where a session is made.
fn in_a_session(body: fn(Session)) {
    fn app() -> Element {
        let session = use_session();
        BODY.with(|body| {
            if let Some(body) = body.take() {
                body(session);
            }
        });
        VNode::empty()
    }
    thread_local! {
        static BODY: Cell<Option<fn(Session)>> = const { Cell::new(None) };
    }
    BODY.with(|slot| slot.set(Some(body)));
    VirtualDom::new(app).rebuild_in_place();
}

fn png() -> Vec<u8> {
    vec![0x89, b'P', b'N', b'G']
}

mod decoding {
    use super::*;

    #[test]
    fn nothing_or_white_space_is_empty() {
        assert_eq!(decoding(""), Decoding::Empty);
        assert_eq!(decoding(" \n\t\u{feff}\u{a0}"), Decoding::Empty);
    }

    #[test]
    fn text_that_is_no_data_uri_is_invalid() {
        assert_eq!(decoding("not a data uri"), Decoding::Invalid);
        assert_eq!(decoding("data:image/pngbase64abc"), Decoding::Invalid);
    }

    #[test]
    fn a_data_uri_is_read_after_it_is_trimmed() {
        let Decoding::Ready(decoded) = decoding("  data:text/plain;base64,SGVsbG8=\n") else {
            panic!("a data URI is read");
        };
        assert_eq!(decoded.mime_type, "text/plain");
        assert_eq!(decoded.decoded_size, 5);
    }
}

mod download {
    use super::*;

    /// A saver that takes a file, and says what it was given.
    fn taking(
        saved: &RefCell<Vec<(Vec<u8>, String, String)>>,
    ) -> impl FnOnce(&[u8], &str, &str) -> bool + '_ {
        |bytes, mime_type, name| {
            saved
                .borrow_mut()
                .push((bytes.to_vec(), mime_type.to_owned(), name.to_owned()));
            true
        }
    }

    #[test]
    fn a_text_uri_is_saved_as_decoded_txt() {
        let saved = RefCell::new(Vec::new());
        let outcome = download_with("data:text/plain;base64,SGVsbG8=", taking(&saved));
        assert_eq!(outcome, Download::Saved("decoded.txt".to_owned()));
        assert_eq!(
            saved.into_inner(),
            [(
                b"Hello".to_vec(),
                "text/plain".to_owned(),
                "decoded.txt".to_owned()
            )]
        );
    }

    #[test]
    fn the_name_takes_the_extension_of_the_type() {
        let saved = RefCell::new(Vec::new());
        assert_eq!(
            download_with("data:image/svg+xml;base64,PHN2Zy8+", taking(&saved)),
            Download::Saved("decoded.svg".to_owned())
        );
        assert_eq!(
            download_with("  data:image/png;base64,iVBORw==\n", taking(&saved)),
            Download::Saved("decoded.png".to_owned())
        );
        assert_eq!(
            saved.borrow().last().map(|(bytes, ..)| bytes.clone()),
            Some(png())
        );
    }

    #[test]
    fn nothing_decoded_downloads_nothing() {
        let refuse = |_: &[u8], _: &str, _: &str| panic!("nothing is saved");
        assert_eq!(download_with("", refuse), Download::Nothing);
        assert_eq!(download_with("not a data uri", refuse), Download::Nothing);
    }

    #[test]
    fn a_uri_that_does_not_decode_fails_without_saving() {
        let refuse = |_: &[u8], _: &str, _: &str| panic!("nothing is saved");
        assert_eq!(
            download_with("data:text/plain;base64,a", refuse),
            Download::Failed
        );
    }

    #[test]
    fn a_browser_that_will_not_save_fails() {
        assert_eq!(
            download_with("data:text/plain;base64,SGVsbG8=", |_, _, _| false),
            Download::Failed
        );
    }
}

mod opening {
    use super::*;

    thread_local! {
        /// The mode each body made opened in.
        static OPENED: RefCell<Vec<Mode>> = const { RefCell::new(Vec::new()) };
    }

    #[component]
    fn Body() -> Element {
        let session = use_session();
        OPENED.with(|opened| opened.borrow_mut().push(session.mode()));
        VNode::empty()
    }

    /// Presses the tile's button, then opens the body twice, as the frame
    /// would a dialog twice. The press and the bodies share a runtime, as they
    /// do in the page.
    fn pressed(place: usize) -> Vec<Mode> {
        fn app() -> Element {
            opened_by(PRESSED.with(Cell::get));
            rsx! {
                Body {}
                Body {}
            }
        }
        thread_local! {
            static PRESSED: Cell<usize> = const { Cell::new(0) };
        }
        PRESSED.with(|pressed| pressed.set(place));
        VirtualDom::new(app).rebuild_in_place();
        OPENED.with(RefCell::take)
    }

    #[test]
    fn the_tile_button_that_was_pressed_is_the_mode_the_body_opens_in() {
        assert_eq!(pressed(1)[0], Mode::Decode);
        assert_eq!(pressed(0)[0], Mode::Encode);
    }

    #[test]
    fn a_body_takes_the_press_so_the_next_one_opens_as_added() {
        assert_eq!(pressed(1), [Mode::Decode, Mode::Encode]);
    }
}

mod session {
    use super::*;

    #[test]
    fn it_starts_with_no_file_and_no_text() {
        in_a_session(|session| {
            assert_eq!(session.file(), None);
            assert_eq!(session.input(), "");
        });
    }

    #[test]
    fn typing_and_switching_are_kept() {
        in_a_session(|mut session| {
            session.type_into("data:".to_owned());
            session.switch(Mode::Decode);
            assert_eq!(session.input(), "data:");
            assert_eq!(session.mode(), Mode::Decode);
        });
    }

    #[test]
    fn a_file_that_arrived_is_shown_and_leaves_the_mode_as_it_is() {
        in_a_session(|mut session| {
            session.switch(Mode::Decode);
            let ticket = session.next_ticket();
            session.arrived(ticket, "a.png", "image/png", Ok(png()));
            assert_eq!(session.mode(), Mode::Decode);
            let file = session.file().map(|file| file.data_uri.clone());
            assert_eq!(file.as_deref(), Some("data:image/png;base64,iVBORw=="));
        });
    }

    #[test]
    fn a_file_that_a_newer_one_made_stale_is_dropped() {
        in_a_session(|mut session| {
            let first = session.next_ticket();
            let second = session.next_ticket();
            session.arrived(first, "old.png", "image/png", Ok(png()));
            assert_eq!(session.file(), None);
            session.arrived(second, "new.png", "image/png", Ok(png()));
            assert_eq!(
                session.file().map(|file| file.file_name.clone()).as_deref(),
                Some("new.png")
            );
            // A late one cannot take it back.
            session.arrived(first, "old.png", "image/png", Ok(vec![]));
            assert_eq!(
                session.file().map(|file| file.file_name.clone()).as_deref(),
                Some("new.png")
            );
        });
    }
}
