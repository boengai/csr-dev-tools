//! What `main`'s `combinePdfPages` does with the pages it is given
//! (`src/utils/combine-pdf.spec.ts`): the merges, and the encrypted files.

use super::stand::{Stand, page, run, text};
use crate::combine::{Kept, combine, keep_only};

mod merging {
    use super::*;

    #[test]
    fn pages_are_merged_in_the_order_they_are_in() {
        let stand = Stand::with(vec![(1, Some(b"A".to_vec())), (2, Some(b"B".to_vec()))]);
        let pages = [
            page(2, "b.pdf", 1),
            page(1, "a.pdf", 0),
            page(2, "b.pdf", 0),
        ];
        let made = run(combine(&stand, &Kept::default(), &pages)).unwrap();
        assert_eq!(text(&made), "B1;A0;B0;");
        assert_eq!(made.skipped, Vec::<String>::new());
    }

    #[test]
    fn a_run_of_one_files_pages_is_one_entry_and_a_file_apart_is_another() {
        let stand = Stand::with(vec![(1, Some(b"A".to_vec())), (2, Some(b"B".to_vec()))]);
        let pages = [
            page(1, "a.pdf", 2),
            page(1, "a.pdf", 0),
            page(2, "b.pdf", 0),
            page(1, "a.pdf", 1),
        ];
        run(combine(&stand, &Kept::default(), &pages)).unwrap();
        assert_eq!(
            *stand.merges.borrow(),
            [vec![
                ("A".to_owned(), vec![2, 0]),
                ("B".to_owned(), vec![0]),
                ("A".to_owned(), vec![1]),
            ]]
        );
    }

    #[test]
    fn no_pages_make_no_pdf() {
        let made = run(combine(&Stand::default(), &Kept::default(), &[])).unwrap();
        assert!(made.bytes.is_empty());
        assert_eq!(made.skipped, Vec::<String>::new());
    }
}

mod encrypted_files {
    use super::*;

    #[test]
    fn a_file_with_an_empty_user_password_is_merged_as_decrypted() {
        for (name, bytes) in [
            ("rc4-128.pdf", fixture!("rc4-128.pdf")),
            ("aes-128.pdf", fixture!("aes-128.pdf")),
            ("aes-256-objstm.pdf", fixture!("aes-256-objstm.pdf")),
            ("rc4-none-filter.pdf", fixture!("rc4-none-filter.pdf")),
            (
                "rc4-none-default-unused.pdf",
                fixture!("rc4-none-default-unused.pdf"),
            ),
        ] {
            let stand = Stand::with(vec![(1, Some(bytes))]);
            let made = run(combine(&stand, &Kept::default(), &[page(1, name, 0)])).unwrap();
            assert_eq!(text(&made), "pdf0;", "{name}");
            assert!(made.skipped.is_empty(), "{name}");
        }
    }

    #[test]
    fn a_plain_file_is_not_decrypted() {
        let stand = Stand::with(vec![(1, Some(fixture!("plain.pdf")))]);
        let kept = Kept::default();
        run(combine(&stand, &kept, &[page(1, "plain.pdf", 0)])).unwrap();
        assert!(kept.borrow().is_empty());
        assert_eq!(stand.merges.borrow().len(), 1);
    }

    #[test]
    fn encrypted_and_plain_pages_are_in_the_order_given() {
        let stand = Stand::with(vec![
            (1, Some(fixture!("aes-256-objstm.pdf"))),
            (2, Some(b"B".to_vec())),
        ]);
        let pages = [page(1, "aes-256-objstm.pdf", 1), page(2, "b.pdf", 0)];
        let made = run(combine(&stand, &Kept::default(), &pages)).unwrap();
        assert_eq!(text(&made), "pdf1;B0;");
        assert_eq!(made.skipped, Vec::<String>::new());
    }

    #[test]
    fn a_file_is_decrypted_once_and_not_read_again() {
        let stand = Stand::with(vec![(1, Some(fixture!("aes-128.pdf")))]);
        let kept = Kept::default();
        run(combine(&stand, &kept, &[page(1, "aes-128.pdf", 0)])).unwrap();
        let again = run(combine(
            &stand,
            &kept,
            &[page(1, "aes-128.pdf", 1), page(1, "aes-128.pdf", 0)],
        ))
        .unwrap();
        assert_eq!(text(&again), "pdf1;pdf0;");
        // Read in the first merge only, and merged as decrypted at once in the
        // second.
        assert_eq!(*stand.reads.borrow(), [1]);
        assert_eq!(stand.merges.borrow().len(), 3);
        assert_eq!(stand.merges.borrow()[2], [("pdf".to_owned(), vec![1, 0])]);
    }

    #[test]
    fn a_file_with_no_page_left_is_let_go() {
        let kept = Kept::default();
        kept.borrow_mut().insert(1, None);
        kept.borrow_mut().insert(2, None);
        keep_only(&kept, [2, 2, 3]);
        assert_eq!(kept.borrow().keys().copied().collect::<Vec<_>>(), [2]);
        // The last card removed leaves nothing, with no merge to do it.
        keep_only(&kept, []);
        assert_eq!(kept.borrow().len(), 0);
    }

    #[test]
    fn what_is_kept_goes_with_the_files_that_are_gone() {
        let stand = Stand::with(vec![
            (1, Some(fixture!("aes-128.pdf"))),
            (2, Some(b"B".to_vec())),
        ]);
        let kept = Kept::default();
        run(combine(&stand, &kept, &[page(1, "aes-128.pdf", 0)])).unwrap();
        assert!(kept.borrow().contains_key(&1));
        run(combine(&stand, &kept, &[page(2, "b.pdf", 0)])).unwrap();
        assert!(kept.borrow().is_empty());
    }

    #[test]
    fn a_file_pdf_lib_cannot_read_after_decrypting_is_skipped_by_name() {
        let stand = Stand {
            unreadable: vec!["pdf"],
            ..Stand::with(vec![
                (1, Some(fixture!("rc4-128.pdf"))),
                (2, Some(b"B".to_vec())),
            ])
        };
        let kept = Kept::default();
        let pages = [page(1, "rc4-128.pdf", 0), page(2, "b.pdf", 0)];
        let made = run(combine(&stand, &kept, &pages)).unwrap();
        assert_eq!(text(&made), "B0;");
        assert_eq!(made.skipped, ["rc4-128.pdf"]);
        // Its decrypted bytes are kept, and it is skipped again with no second
        // read and no second decrypt.
        let again = run(combine(&stand, &kept, &pages)).unwrap();
        assert_eq!(again.skipped, ["rc4-128.pdf"]);
        assert_eq!(
            stand.reads.borrow().iter().filter(|&&id| id == 1).count(),
            1
        );
    }
}
