//! What each thing the visitor does changes, apart from the drawing.

use std::cell::RefCell;

use logic_color_picker::pixel_to_color;

use super::*;

type Body = Box<dyn FnOnce(Session)>;

thread_local! {
    /// What the next render of the stand-in Tool does with its session: each
    /// test runs on its own thread.
    static NEXT: RefCell<Option<Body>> = const { RefCell::new(None) };
}

/// The stand-in Tool: a body that makes a session, as the Tool's does, and
/// hands it to the test.
fn stand_in() -> Element {
    let session = use_session();
    if let Some(body) = NEXT.with(|next| next.borrow_mut().take()) {
        body(session);
    }
    rsx! {}
}

/// Runs `body` where a session is made, which is in the body of a Tool.
fn in_a_session(body: impl FnOnce(Session) + 'static) {
    NEXT.with(|next| *next.borrow_mut() = Some(Box::new(body)));
    VirtualDom::new(stand_in).rebuild_in_place();
}

/// An image of 4 by 2 pixels whose pixel at a column and a row is the grey of
/// column + 10 * row, and which a read at the last pixel cannot give.
fn image() -> Shown {
    Shown::new(
        "blob:image".to_owned(),
        (4, 2),
        Box::new(|column, row| {
            (column < 3 || row < 1).then(|| {
                let shade = u8::try_from(column + 10 * row).unwrap_or(0);
                pixel_to_color(shade, shade, shade)
            })
        }),
    )
}

/// A point on the image shown at 40 by 20, ten shown pixels to each of its own.
fn at(x: f64, y: f64) -> Point {
    Point {
        offset: (x, y),
        shown: (40.0, 20.0),
    }
}

fn hexes(session: &Session) -> Vec<String> {
    session
        .palette()
        .swatches()
        .iter()
        .map(|swatch| swatch.color.hex.clone())
        .collect()
}

/// A session that has been given the image.
fn with_image(session: &mut Session) {
    let ticket = session.next_ticket();
    session.arrived(ticket, Ok(image()));
}

#[test]
fn a_new_session_shows_nothing() {
    in_a_session(|session| {
        assert_eq!(session.url(), None);
        assert!(session.palette().is_empty());
        assert_eq!(session.hover(), None);
    });
}

#[test]
fn the_image_is_shown_by_its_url() {
    in_a_session(|mut session| {
        with_image(&mut session);
        assert_eq!(session.url().as_deref(), Some("blob:image"));
    });
}

mod picking {
    use super::*;

    #[test]
    fn a_click_adds_the_colour_under_it_newest_first() {
        in_a_session(|mut session| {
            with_image(&mut session);
            session.pick(at(0.0, 0.0));
            session.pick(at(25.0, 0.0));
            assert_eq!(hexes(&session), ["#020202", "#000000"]);
        });
    }

    #[test]
    fn a_click_reads_the_pixel_it_is_over_in_the_image_s_own_size() {
        in_a_session(|mut session| {
            with_image(&mut session);
            // Column 3 of row 0, and column 1 of row 1: 3 and 11.
            session.pick(at(39.9, 0.0));
            session.pick(at(10.0, 10.0));
            assert_eq!(hexes(&session), ["#0b0b0b", "#030303"]);
        });
    }

    #[test]
    fn a_click_the_image_cannot_read_adds_nothing() {
        in_a_session(|mut session| {
            with_image(&mut session);
            session.pick(at(39.9, 19.9));
            assert!(session.palette().is_empty());
        });
    }

    #[test]
    fn a_click_with_no_image_adds_nothing() {
        in_a_session(|mut session| {
            session.pick(at(1.0, 1.0));
            assert!(session.palette().is_empty());
        });
    }

    #[test]
    fn the_palette_keeps_ten() {
        in_a_session(|mut session| {
            with_image(&mut session);
            for _ in 0..11 {
                session.pick(at(0.0, 0.0));
            }
            session.pick(at(30.0, 0.0));
            assert_eq!(session.palette().len(), 10);
            assert_eq!(hexes(&session)[0], "#030303");
        });
    }

    #[test]
    fn clear_palette_empties_it_and_keeps_the_image() {
        in_a_session(|mut session| {
            with_image(&mut session);
            session.pick(at(0.0, 0.0));
            session.clear();
            assert!(session.palette().is_empty());
            assert!(session.url().is_some());
        });
    }
}

mod hovering {
    use super::*;

    #[test]
    fn the_colour_under_the_pointer_is_shown() {
        in_a_session(|mut session| {
            with_image(&mut session);
            session.look_at(at(10.0, 0.0));
            assert_eq!(session.hover(), Some(pixel_to_color(1, 1, 1)));
            session.look_at(at(20.0, 0.0));
            assert_eq!(session.hover(), Some(pixel_to_color(2, 2, 2)));
        });
    }

    #[test]
    fn a_pixel_that_cannot_be_read_clears_it() {
        in_a_session(|mut session| {
            with_image(&mut session);
            session.look_at(at(10.0, 0.0));
            session.look_at(at(39.9, 19.9));
            assert_eq!(session.hover(), None);
        });
    }

    #[test]
    fn hovering_adds_nothing_to_the_palette() {
        in_a_session(|mut session| {
            with_image(&mut session);
            session.look_at(at(10.0, 0.0));
            assert!(session.palette().is_empty());
        });
    }
}

mod adding {
    use super::*;

    #[test]
    fn a_new_image_starts_a_new_palette() {
        in_a_session(|mut session| {
            with_image(&mut session);
            session.pick(at(0.0, 0.0));
            with_image(&mut session);
            assert!(session.palette().is_empty());
        });
    }

    #[test]
    fn a_new_image_clears_the_colour_under_the_pointer() {
        in_a_session(|mut session| {
            with_image(&mut session);
            session.look_at(at(10.0, 0.0));
            assert!(session.hover().is_some());
            with_image(&mut session);
            assert_eq!(session.hover(), None);
        });
    }

    #[test]
    fn an_image_that_fails_leaves_what_was_shown() {
        in_a_session(|mut session| {
            with_image(&mut session);
            session.pick(at(0.0, 0.0));
            let ticket = session.next_ticket();
            session.arrived(ticket, Err(Failure::Size { too_large: true }));
            assert!(session.url().is_some());
            assert_eq!(session.palette().len(), 1);
        });
    }

    #[test]
    fn an_image_that_arrives_after_a_newer_ask_is_dropped() {
        in_a_session(|mut session| {
            let stale = session.next_ticket();
            let _newer = session.next_ticket();
            session.arrived(stale, Ok(image()));
            assert_eq!(session.url(), None);
        });
    }

    #[test]
    fn the_latest_ask_is_the_one_whose_image_is_taken() {
        in_a_session(|mut session| {
            let _stale = session.next_ticket();
            let latest = session.next_ticket();
            assert!(session.is_latest(latest));
            session.arrived(latest, Ok(image()));
            assert!(session.url().is_some());
        });
    }

    #[test]
    fn no_file_is_nothing_to_add() {
        in_a_session(|mut session| {
            session.add(&[]);
            assert_eq!(*session.latest.peek(), 0);
        });
    }
}

mod failures {
    use super::*;

    #[test]
    fn each_failure_says_what_it_was() {
        assert_eq!(Failure::Size { too_large: true }.message(), TOO_LARGE);
        assert_eq!(Failure::Size { too_large: false }.message(), FAILED);
        assert_eq!(
            Failure::Unreadable(platform::Error::Unsupported).message(),
            FAILED
        );
    }
}

mod refusing {
    use super::*;

    #[test]
    fn a_file_that_is_no_image_is_refused_whatever_its_size() {
        assert_eq!(refusal("text/plain", 10), Some(NOT_AN_IMAGE));
        assert_eq!(refusal("", 10), Some(NOT_AN_IMAGE));
        assert_eq!(refusal("text/plain", u64::MAX), Some(NOT_AN_IMAGE));
    }

    #[test]
    fn an_image_over_64_mib_is_too_large() {
        assert_eq!(refusal("image/png", 64 * 1024 * 1024), None);
        assert_eq!(refusal("image/png", 64 * 1024 * 1024 + 1), Some(TOO_LARGE));
    }

    #[test]
    fn an_image_is_taken() {
        assert_eq!(refusal("image/svg+xml", 0), None);
    }
}
