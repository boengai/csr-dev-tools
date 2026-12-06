//! What `main`'s `combinePdfPages` does with the pages it is given
//! (`src/utils/combine-pdf.spec.ts`), with a stand-in for the browser.

use std::cell::RefCell;
use std::collections::HashMap;
use std::future::Future;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

use bridges::BridgeError;
use bridges::pdf_lib::{Merged, Source};

use ui::kits::sortable_pdf::Compiled;

use crate::combine::{Host, Kept, Page, combine};

macro_rules! fixture {
    ($name:literal) => {
        include_bytes!(concat!("../../../../../src/test/fixtures/pdf/", $name)).to_vec()
    };
}

/// The label a stand-in file shows in the merged bytes: a decrypted file is a
/// PDF of the decrypt step's, and the others are the words they hold.
fn label(bytes: &[u8]) -> String {
    if bytes.starts_with(b"%PDF") {
        "pdf".to_owned()
    } else {
        String::from_utf8_lossy(bytes).into_owned()
    }
}

fn holds_encrypt(bytes: &[u8]) -> bool {
    bytes.windows(8).any(|window| window == b"/Encrypt")
}

/// One merge entry: the label of the file and the pages taken from it.
type Entry = (String, Vec<u32>);

/// pdf-lib as far as the merge needs it: a file that holds `/Encrypt` is
/// unreadable, and so is a file the test lists. A page is `<label><page>;` in
/// the bytes, so that the order is plain to read.
#[derive(Default)]
struct Stand {
    files: HashMap<u64, Option<Vec<u8>>>,
    unreadable: Vec<&'static str>,
    failure: Option<BridgeError>,
    /// Fails only this merge of the Tool's (the first is 0), not every one.
    fail_on: Option<usize>,
    reads: RefCell<Vec<u64>>,
    /// Each merge: its entries as the label of the file and its pages.
    merges: RefCell<Vec<Vec<Entry>>>,
}

impl Host for Stand {
    fn read(&self, file: u64) -> impl Future<Output = Option<Vec<u8>>> {
        self.reads.borrow_mut().push(file);
        std::future::ready(self.files.get(&file).and_then(Clone::clone))
    }

    fn merge(&self, sources: &[Source<'_>]) -> impl Future<Output = Result<Merged, BridgeError>> {
        std::future::ready(self.merged(sources))
    }
}

impl Stand {
    fn merged(&self, sources: &[Source<'_>]) -> Result<Merged, BridgeError> {
        let this = self.merges.borrow().len();
        self.merges.borrow_mut().push(
            sources
                .iter()
                .map(|source| (label(source.bytes), source.pages.to_vec()))
                .collect(),
        );
        if let Some(failure) = &self.failure
            && self.fail_on.is_none_or(|on| on == this)
        {
            return Err(failure.clone());
        }
        let mut merged = Merged::default();
        for (place, source) in (0..).zip(sources) {
            let name = label(source.bytes);
            if holds_encrypt(source.bytes) || self.unreadable.contains(&name.as_str()) {
                merged.skipped.push(place);
                continue;
            }
            for page in source.pages {
                merged.pdf.extend(format!("{name}{page};").bytes());
                merged.page_count += 1;
            }
        }
        Ok(merged)
    }
}

impl Stand {
    fn with(files: Vec<(u64, Option<Vec<u8>>)>) -> Self {
        Self {
            files: files.into_iter().collect(),
            ..Self::default()
        }
    }
}

fn page(file: u64, name: &str, index: u32) -> Page {
    Page {
        file,
        name: name.to_owned(),
        index,
    }
}

fn run<T>(future: impl Future<Output = T>) -> T {
    let mut future = pin!(future);
    let Poll::Ready(made) = future
        .as_mut()
        .poll(&mut Context::from_waker(Waker::noop()))
    else {
        panic!("the stand-in browser answers at once")
    };
    made
}

fn text(bytes: &Compiled) -> String {
    String::from_utf8_lossy(bytes.bytes.as_slice()).into_owned()
}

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
        // The first merge held both pages as one run, and nothing of it is
        // merged the second time.
        assert_eq!(stand.merges.borrow().len(), 3);
    }

    #[test]
    fn a_file_the_decrypt_step_would_get_wrong_is_skipped_rather_than_merged() {
        for name in [
            "rc4-identity-array.pdf",
            "rc4-none-default.pdf",
            "aes-128-bad-length.pdf",
            "rc4-clear-attachment.pdf",
            "aes-128-clear-attachment.pdf",
        ] {
            let bytes = std::fs::read(format!(
                "{}/../../../src/test/fixtures/pdf/{name}",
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
