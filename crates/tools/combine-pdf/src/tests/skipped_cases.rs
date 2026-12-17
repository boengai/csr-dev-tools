//! The files `main`'s `combinePdfPages` leaves out, and the merges that fail.

use bridges::BridgeError;

use super::stand::{Stand, page, run, text};
use crate::combine::{Kept, combine};

mod skipped_files {
    use super::*;

    #[test]
    fn a_file_that_needs_a_password_is_skipped_and_the_others_kept() {
        let stand = Stand::with(vec![
            (1, Some(fixture!("locked.pdf"))),
            (2, Some(b"B".to_vec())),
        ]);
        let pages = [
            page(1, "locked.pdf", 0),
            page(2, "b.pdf", 0),
            page(1, "locked.pdf", 1),
        ];
        let made = run(combine(&stand, &Kept::default(), &pages)).unwrap();
        assert_eq!(made.skipped, ["locked.pdf"]);
        assert_eq!(text(&made), "B0;");
    }

    #[test]
    fn a_file_that_cannot_be_decrypted_is_tried_once_and_not_read_again() {
        let stand = Stand::with(vec![(1, Some(fixture!("locked.pdf")))]);
        let kept = Kept::default();
        let pages = [page(1, "locked.pdf", 0), page(1, "locked.pdf", 1)];
        run(combine(&stand, &kept, &pages)).unwrap();
        assert_eq!(kept.borrow().get(&1), Some(&None));
        let again = run(combine(&stand, &kept, &pages)).unwrap();
        assert_eq!(again.skipped, ["locked.pdf"]);
        assert_eq!(*stand.reads.borrow(), [1]);
        // One merge each time: the first recovers nothing, so it is not made
        // again, and the second holds no file.
        assert_eq!(stand.merges.borrow().len(), 2);
    }

    #[test]
    fn a_file_the_decrypt_step_would_get_wrong_is_skipped_rather_than_merged() {
        for name in [
            "rc4-identity-array.pdf",
            "rc4-none-default.pdf",
            "aes-128-bad-length.pdf",
        ] {
            let bytes = std::fs::read(format!(
                "{}/../../logic/pdf-decrypt/tests/fixtures/pdf/{name}",
                env!("CARGO_MANIFEST_DIR")
            ))
            .unwrap();
            let stand = Stand::with(vec![(1, Some(bytes)), (2, Some(b"B".to_vec()))]);
            let pages = [page(1, name, 0), page(2, "b.pdf", 0)];
            let made = run(combine(&stand, &Kept::default(), &pages)).unwrap();
            assert_eq!(made.skipped, [name], "{name}");
            assert_eq!(text(&made), "B0;", "{name}");
        }
    }

    /// #285: `/EFF /Identity` leaves the attachment clear while the pages are
    /// encrypted, which lopdf, reading no `/EFF`, would scramble (RC4) or empty
    /// (AES).
    #[test]
    fn a_file_with_a_clear_attachment_is_merged_with_it_intact() {
        for name in ["rc4-clear-attachment.pdf", "aes-128-clear-attachment.pdf"] {
            let bytes = std::fs::read(format!(
                "{}/../../logic/pdf-decrypt/tests/fixtures/pdf/{name}",
                env!("CARGO_MANIFEST_DIR")
            ))
            .unwrap();
            let stand = Stand::with(vec![(1, Some(bytes)), (2, Some(b"B".to_vec()))]);
            let kept = Kept::default();
            let pages = [page(1, name, 0), page(2, "b.pdf", 0)];
            let made = run(combine(&stand, &kept, &pages)).unwrap();
            assert_eq!(made.skipped, Vec::<String>::new(), "{name}");
            assert_eq!(text(&made), "pdf0;B0;", "{name}");
            // What the merge was handed is the decrypt step's output, with the
            // attachment as the file holds it.
            let kept = kept.borrow();
            let decrypted = kept.get(&1).and_then(Option::as_ref).unwrap();
            assert!(!decrypted.windows(8).any(|window| window == b"/Encrypt"));
            assert!(
                decrypted
                    .windows(b"clear attachment".len())
                    .any(|window| window == b"clear attachment"),
                "{name}"
            );
        }
    }

    #[test]
    fn nothing_recovered_is_one_merge() {
        let stand = Stand::with(vec![
            (1, Some(fixture!("locked.pdf"))),
            (2, Some(b"B".to_vec())),
        ]);
        let pages = [page(1, "locked.pdf", 0), page(2, "b.pdf", 0)];
        let made = run(combine(&stand, &Kept::default(), &pages)).unwrap();
        assert_eq!(text(&made), "B0;");
        assert_eq!(stand.merges.borrow().len(), 1);
    }

    #[test]
    fn every_file_skipped_leaves_no_pdf_and_the_names() {
        let stand = Stand::with(vec![(1, Some(fixture!("locked.pdf")))]);
        let made = run(combine(
            &stand,
            &Kept::default(),
            &[page(1, "locked.pdf", 0)],
        ))
        .unwrap();
        assert!(made.bytes.is_empty());
        assert_eq!(made.skipped, ["locked.pdf"]);
    }

    #[test]
    fn two_files_of_one_name_are_named_each() {
        let stand = Stand::with(vec![
            (1, Some(fixture!("locked.pdf"))),
            (2, Some(fixture!("locked.pdf"))),
        ]);
        let pages = [
            page(1, "locked.pdf", 0),
            page(2, "locked.pdf", 0),
            page(1, "locked.pdf", 1),
        ];
        let made = run(combine(&stand, &Kept::default(), &pages)).unwrap();
        assert_eq!(made.skipped, ["locked.pdf", "locked.pdf"]);
    }

    #[test]
    fn skipped_names_are_in_the_order_the_files_first_appear() {
        let stand = Stand::with(vec![
            (1, Some(fixture!("locked.pdf"))),
            (2, Some(b"B".to_vec())),
            (3, None),
        ]);
        let pages = [
            page(3, "gone.pdf", 0),
            page(2, "b.pdf", 0),
            page(1, "locked.pdf", 0),
        ];
        let made = run(combine(&stand, &Kept::default(), &pages)).unwrap();
        assert_eq!(made.skipped, ["gone.pdf", "locked.pdf"]);
    }

    #[test]
    fn a_file_that_can_no_longer_be_read_is_skipped_and_tried_again_next_time() {
        let mut stand = Stand::with(vec![(1, None), (2, Some(b"B".to_vec()))]);
        let kept = Kept::default();
        let pages = [page(1, "gone.pdf", 0), page(2, "b.pdf", 0)];
        let made = run(combine(&stand, &kept, &pages)).unwrap();
        assert_eq!(made.skipped, ["gone.pdf"]);
        assert_eq!(text(&made), "B0;");
        assert!(kept.borrow().is_empty());
        stand.files.insert(1, Some(b"A".to_vec()));
        let again = run(combine(&stand, &kept, &pages)).unwrap();
        assert_eq!(again.skipped, Vec::<String>::new());
        assert_eq!(text(&again), "A0;B0;");
    }
}

mod failing {
    use super::*;

    fn failing(message: &str) -> Stand {
        Stand {
            failure: Some(BridgeError::Engine(message.to_owned())),
            ..Stand::with(vec![(1, Some(b"A".to_vec()))])
        }
    }

    #[test]
    fn a_failure_is_the_bridges_message() {
        let failed = run(combine(
            &failing("Expected instance of PDFDocument"),
            &Kept::default(),
            &[page(1, "a.pdf", 0)],
        ));
        assert_eq!(failed.unwrap_err(), "Expected instance of PDFDocument");
    }

    #[test]
    fn a_failure_with_no_message_says_it_could_not_make_the_pdf() {
        let failed = run(combine(
            &failing(""),
            &Kept::default(),
            &[page(1, "a.pdf", 0)],
        ));
        assert_eq!(failed.unwrap_err(), "Failed to generate PDF");
    }

    #[test]
    fn a_failure_in_the_second_merge_keeps_what_was_decrypted() {
        let stand = Stand {
            failure: Some(BridgeError::Load("offline".to_owned())),
            fail_on: Some(1),
            ..Stand::with(vec![(1, Some(fixture!("aes-128.pdf")))])
        };
        let kept = Kept::default();
        let pages = [page(1, "aes-128.pdf", 0)];
        assert_eq!(run(combine(&stand, &kept, &pages)).unwrap_err(), "offline");
        // The next merge decrypts nothing and reads nothing: it is one merge of
        // the decrypted bytes.
        let again = run(combine(&stand, &kept, &pages)).unwrap();
        assert_eq!(text(&again), "pdf0;");
        assert_eq!(*stand.reads.borrow(), [1]);
        assert_eq!(stand.merges.borrow().len(), 3);
    }
}
