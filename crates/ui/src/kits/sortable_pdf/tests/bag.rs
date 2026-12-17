//! The bag: its order, its skipped names and the notice they make.

use std::cell::Cell;
use std::rc::Rc;

use dioxus::prelude::*;

use super::super::bag::{has_extension, partition};
use super::super::{Entry, SortableBag, skipped_notice, use_sortable_bag};
use crate::primitives::sortable_grid::Move;

#[derive(Clone, Debug, PartialEq)]
struct Pic {
    id: &'static str,
    turns: u8,
}

impl Entry for Pic {
    fn id(&self) -> &str {
        self.id
    }
    fn label(&self) -> &str {
        self.id
    }
}

fn pic(id: &'static str) -> Pic {
    Pic { id, turns: 0 }
}

#[derive(Clone, Default)]
struct Kept(Rc<Cell<Option<SortableBag<Pic>>>>);

fn mount() -> (VirtualDom, SortableBag<Pic>) {
    let kept = Kept::default();
    let mut vdom = VirtualDom::new(|| {
        let bag = use_sortable_bag::<Pic>();
        use_context::<Kept>().0.set(Some(bag));
        rsx! {}
    })
    .with_root_context(kept.clone());
    vdom.rebuild_in_place();
    let bag = kept.0.get().unwrap();
    (vdom, bag)
}

fn ids(bag: &SortableBag<Pic>) -> Vec<&'static str> {
    bag.items().iter().map(|item| item.id).collect()
}

#[test]
fn items_are_added_after_the_ones_there_and_removed_by_id() {
    let (vdom, bag) = mount();
    vdom.in_runtime(|| {
        bag.add(vec![pic("a"), pic("b")]);
        bag.add(vec![pic("c")]);
        assert_eq!(ids(&bag), ["a", "b", "c"]);
        bag.remove("b");
        bag.remove("nope");
        assert_eq!(ids(&bag), ["a", "c"]);
    });
}

#[test]
fn an_item_is_changed_in_its_place_and_an_unknown_id_changes_nothing() {
    let (vdom, bag) = mount();
    vdom.in_runtime(|| {
        bag.add(vec![pic("a"), pic("b")]);
        bag.update("b", |item| item.turns = 3);
        bag.update("zz", |item| item.turns = 9);
        assert_eq!(bag.items(), [pic("a"), Pic { id: "b", turns: 3 }]);
    });
}

#[test]
fn a_move_the_grid_tells_reorders_and_the_grid_is_given_the_new_order() {
    let (vdom, bag) = mount();
    vdom.in_runtime(|| {
        bag.add(vec![pic("a"), pic("b"), pic("c")]);
        bag.apply(Move { from: 0, to: 2 });
        assert_eq!(ids(&bag), ["b", "c", "a"]);
        let sortable: Vec<_> = bag.sortable().into_iter().map(|item| item.id).collect();
        assert_eq!(sortable, ["b", "c", "a"]);
    });
}

#[test]
fn a_rejected_name_is_named_once_and_after_the_ones_before() {
    let (vdom, bag) = mount();
    vdom.in_runtime(|| {
        bag.reject("x.pdf");
        bag.reject("y.pdf");
        bag.reject("x.pdf");
        assert_eq!(bag.skipped(), ["x.pdf", "y.pdf"]);
    });
}

#[test]
fn reset_empties_the_items_and_the_skipped_names() {
    let (vdom, bag) = mount();
    vdom.in_runtime(|| {
        bag.add(vec![pic("a")]);
        bag.reject("x.pdf");
        bag.reset();
        assert_eq!(bag.items().len() + bag.skipped().len(), 0);
    });
}

#[test]
fn a_name_ends_in_one_of_the_extensions_in_any_case() {
    let pdf = ["pdf"];
    assert!(has_extension("a.pdf", &pdf));
    assert!(has_extension("A.PDF", &pdf));
    assert!(has_extension("my.report.Pdf", &pdf));
    assert!(has_extension(".pdf", &pdf));
    for name in ["pdf", "a.pdf.txt", "apdf", "a.pdf ", "a.txt", ""] {
        assert!(!has_extension(name, &pdf), "{name}");
    }
    // The list may be written in any case too.
    assert!(has_extension("a.pdf", &["PDF"]) && has_extension("a.PDF", &["Pdf"]));
    let images = ["png", "jpg", "jpeg"];
    assert!(has_extension("a.JPEG", &images));
    assert!(has_extension("a.png", &images));
    assert!(!has_extension("a.gif", &images));
}

#[test]
fn files_are_split_by_extension_and_the_names_of_the_others_are_kept_in_order() {
    let files = vec!["a.pdf", "b.txt", "c.PDF", "d"];
    let (accepted, rejected) = partition(files, |name| (*name).to_owned(), &["pdf"]);
    assert_eq!(accepted, ["a.pdf", "c.PDF"]);
    assert_eq!(rejected, ["b.txt", "d"]);
}

#[test]
fn the_notice_counts_the_files_and_names_each() {
    assert_eq!(skipped_notice(&[]), None);
    assert_eq!(
        skipped_notice(&["locked.pdf".to_owned()]).as_deref(),
        Some("Skipped 1 unsupported file: locked.pdf")
    );
    assert_eq!(
        skipped_notice(&["a.txt".to_owned(), "b.txt".to_owned(), "a.txt".to_owned()]).as_deref(),
        Some("Skipped 3 unsupported files: a.txt, b.txt, a.txt")
    );
}
