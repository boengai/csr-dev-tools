use dioxus::core::AttributeValue;

use super::item;
use crate::primitives::menu::list::{ItemRow, Layer};
use crate::primitives::menu::state::use_state;
use crate::primitives::menu::*;
use crate::test_support::drawn::{draw, is_unset};
use crate::test_support::templates::templates;
use crate::test_support::text;

#[test]
fn the_closed_trigger_is_a_collapsed_menu_button_with_its_label() {
    fn app() -> Element {
        rsx! {
            DropdownMenu {
                label: "Import",
                test_id: "import-dropdown-btn",
                items: vec![item("Import SQL"), item("Import JSON")],
            }
        }
    }
    let fixed = templates(app);
    assert!(
        fixed.attributes.contains(&("aria-haspopup", "menu"))
            && fixed.attributes.contains(&("tabindex", "0")),
        "{:?}",
        fixed.attributes
    );
    let drawn = draw(app);
    assert_eq!(drawn.attributes.get("aria-expanded"), Some(&text("false")));
    assert_eq!(drawn.attributes.get("data-state"), Some(&text("closed")));
    assert_eq!(
        drawn.attributes.get("data-testid"),
        Some(&text("import-dropdown-btn"))
    );
    assert!(is_unset(&drawn, "aria-controls"), "no menu to control");
    assert!(is_unset(&drawn, "data-disabled"));
    assert!(
        matches!(drawn.attributes.get("id"), Some(AttributeValue::Text(id)) if id.starts_with("menu-") && id.ends_with("-trigger")),
        "an id of its own, for the menu to point back to: {:?}",
        drawn.attributes.get("id")
    );
    assert!(
        drawn.texts.contains(&"Import".to_owned()),
        "{:?}",
        drawn.texts
    );
    assert!(
        !drawn.texts.contains(&"Import SQL".to_owned()),
        "no item is drawn while closed: {:?}",
        drawn.texts
    );
}

#[test]
fn what_a_caller_leaves_out_is_not_set_on_the_trigger() {
    fn app() -> Element {
        rsx! {
            DropdownMenu { label: "Export", items: vec![item("Export SQL")] }
        }
    }
    assert!(is_unset(&draw(app), "data-testid"));
}

#[test]
fn a_disabled_menu_disables_its_trigger() {
    fn app() -> Element {
        rsx! {
            DropdownMenu {
                label: "Export",
                items: vec![item("Export SQL")],
                disabled: true,
            }
        }
    }
    let drawn = draw(app);
    assert_eq!(
        drawn.attributes.get("disabled"),
        Some(&AttributeValue::Bool(true))
    );
    assert_eq!(drawn.attributes.get("data-disabled"), Some(&text("")));
}

/// A state that is open, as a press or a key leaves it, given to what is
/// inside the menu. `at` is the highlighted item.
#[component]
fn Open(items: Vec<MenuItem>, at: Option<usize>, children: Element) -> Element {
    let items = use_signal(|| items);
    let state = use_state(items.into());
    use_context_provider(|| state);
    use_hook(move || state.open_list(at));
    rsx! {
        {children}
    }
}

#[test]
fn the_open_trigger_says_it_is_expanded_and_points_at_its_menu() {
    fn app() -> Element {
        let items = use_signal(|| vec![item("Import SQL")]);
        let state = use_state(items.into());
        use_context_provider(|| state);
        use_hook(move || state.open_list(None));
        rsx! {
            super::trigger::Trigger {
                id: "menu-9-trigger",
                list_id: "menu-9",
                label: "Import",
                disabled: false,
            }
        }
    }
    let drawn = draw(app);
    assert_eq!(drawn.attributes.get("aria-expanded"), Some(&text("true")));
    assert_eq!(drawn.attributes.get("data-state"), Some(&text("open")));
    assert_eq!(drawn.attributes.get("aria-controls"), Some(&text("menu-9")));
}

#[test]
fn the_open_menu_lists_its_items_in_order_and_is_named_by_its_trigger() {
    fn app() -> Element {
        rsx! {
            Open {
                items: vec![item("Export SQL"), item("Export JSON")],
                at: None,
                Layer { list_id: "menu-9", trigger_id: "menu-9-trigger" }
            }
        }
    }
    let fixed = templates(app);
    for attribute in [
        ("role", "menu"),
        ("aria-orientation", "vertical"),
        ("popover", "manual"),
        ("tabindex", "-1"),
    ] {
        assert!(
            fixed.attributes.contains(&attribute),
            "{attribute:?} in {:?}",
            fixed.attributes
        );
    }
    let drawn = draw(app);
    assert_eq!(drawn.attributes.get("id"), Some(&text("menu-9")));
    assert_eq!(
        drawn.attributes.get("aria-labelledby"),
        Some(&text("menu-9-trigger"))
    );
    assert_eq!(drawn.attributes.get("data-side"), Some(&text("bottom")));
    let rows: Vec<&String> = drawn
        .texts
        .iter()
        .filter(|text| text.starts_with("Export"))
        .collect();
    assert_eq!(rows.len(), 2, "{:?}", drawn.texts);
    assert!(rows.contains(&&"Export SQL".to_owned()) && rows.contains(&&"Export JSON".to_owned()));
}

/// A row among the context a menu gives it: `at` is the highlighted item.
fn row(item: MenuItem, at: Option<usize>) -> Element {
    rsx! {
        Open { items: vec![], at,
            ItemRow { index: 0, item }
        }
    }
}

fn current_row() -> Element {
    row(
        item("Export SQL").active(true).test_id("export-sql-btn"),
        Some(0),
    )
}

fn other_row() -> Element {
    row(item("Export JSON"), None)
}

#[test]
fn an_item_says_whether_it_is_the_current_one_and_whether_it_has_focus() {
    let fixed = templates(current_row);
    assert!(
        fixed.attributes.contains(&("role", "menuitem"))
            && fixed.attributes.contains(&("tabindex", "-1")),
        "{:?}",
        fixed.attributes
    );
    let drawn = draw(current_row);
    assert_eq!(drawn.attributes.get("data-state"), Some(&text("active")));
    assert_eq!(drawn.attributes.get("data-highlighted"), Some(&text("")));
    assert_eq!(
        drawn.attributes.get("data-testid"),
        Some(&text("export-sql-btn"))
    );

    let drawn = draw(other_row);
    assert_eq!(drawn.attributes.get("data-state"), Some(&text("inactive")));
    assert!(is_unset(&drawn, "data-highlighted"));
    assert!(is_unset(&drawn, "data-testid"));
}
