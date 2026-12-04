//! What the select-and-checkbox row draws, and how what it chose is held.

use super::super::choice::{self, tests::of};
use super::super::kind::Compute;
use super::super::run::use_transform;
use super::super::selects::Picks;
use super::*;
use crate::shells::codec::SelectChoice;
use dioxus::core::{AttributeValue, Mutation};

/// `main`'s YAML Formatter: an Indent select and a Sort Keys box.
const ROW: SelectCheckRow = SelectCheckRow {
    controls: SelectCheck {
        select: RowSelect {
            label: "Indent",
            options: &[
                SelectChoice {
                    value: "2",
                    label: "2 spaces",
                },
                SelectChoice {
                    value: "4",
                    label: "4 spaces",
                },
            ],
            initial: "2",
            only_while: None,
        },
        check: RowCheck {
            label: "Sort Keys",
            id: "yaml-sort-keys",
        },
    },
    result_label: "Formatted YAML",
};

#[test]
fn the_tool_opens_on_the_selects_initial_value_with_the_box_off() {
    assert_eq!(ROW.initial(), "2\u{1f}0");
    assert!(!Picked::of(&ROW.initial()).is_on(0));
}

#[test]
fn the_output_is_named_for_the_row_whatever_is_chosen() {
    assert_eq!(ROW.label("4\u{1f}1"), "Formatted YAML");
}

#[test]
fn a_click_flips_the_box_and_keeps_the_select() {
    let chosen = with_value("4\u{1f}0", CHECK, flag(true), 2);
    assert_eq!(chosen, "4\u{1f}1");
    assert!(Picked::of(&chosen).is_on(0));
    assert_eq!(Picked::of(&chosen).option(), "4");
    assert_eq!(with_value(&chosen, CHECK, flag(false), 2), "4\u{1f}0");
}

#[test]
fn a_pick_keeps_the_box() {
    let chosen = with_value("2\u{1f}1", SELECT, "4", 2);
    assert_eq!(chosen, "4\u{1f}1");
    assert_eq!(Picks::of(&chosen).value(CHECK), "1");
}

/// A click and a pick before a redraw: the second starts from what the first chose.
#[test]
fn a_click_and_a_pick_before_a_redraw_both_stand() {
    let first = with_value(&ROW.initial(), CHECK, flag(true), 2);
    assert_eq!(with_value(&first, SELECT, "4", 2), "4\u{1f}1");
}

fn row_edits(chosen: &'static str) -> choice::tests::Drawn {
    choice::tests::row_edits(&ROW, chosen, "")
}

#[test]
fn the_row_has_the_select_under_its_label_and_the_box_in_its_own() {
    let (attributes, texts) = row_edits("2\u{1f}0");
    let mut labelled = of(&attributes, "for");
    labelled.sort_unstable();
    assert_eq!(labelled, ["selects-0", "yaml-sort-keys"]);
    assert!(of(&attributes, "id").contains(&"yaml-sort-keys"));
    for text in ["Indent", "2 spaces", "Sort Keys"] {
        assert!(texts.iter().any(|drawn| drawn == text), "{text}");
    }
}

/// Whether drawing the row with `chosen` sets the box checked.
fn checked(chosen: &'static str) -> Option<bool> {
    let mut vdom = VirtualDom::new_with_props(
        |chosen: &'static str| {
            let compute = Compute::Chosen(|source, _| Ok(source.to_owned()));
            let transform = use_transform(compute, chosen, None);
            ROW.draw(transform)
        },
        chosen,
    );
    vdom.rebuild_to_vec()
        .edits
        .into_iter()
        .find_map(|edit| match edit {
            Mutation::SetAttribute {
                name: "checked",
                value: AttributeValue::Bool(on),
                ..
            } => Some(on),
            _ => None,
        })
}

#[test]
fn the_box_shows_what_the_row_holds() {
    assert_eq!(checked("2\u{1f}1"), Some(true));
    assert_eq!(checked("2\u{1f}0"), Some(false));
}
