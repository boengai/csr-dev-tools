use super::{item, note, render};
use crate::primitives::menu::state::{labels, use_state};
use crate::primitives::menu::*;

#[test]
fn a_pick_calls_the_items_handler_once_and_closes_the_menu() {
    fn app() -> Element {
        let items = use_signal(|| {
            vec![
                MenuItem::new("A", |()| note("A called")),
                MenuItem::new("B", |()| note("B called")),
            ]
        });
        let state = use_state(items.into());
        use_hook(move || {
            state.open_list(Some(1));
            note(format!("open {}", (state.open)()));
            state.select(1);
            note(format!("open {}", (state.open)()));
        });
        rsx! {}
    }
    assert_eq!(render(app), ["open true", "B called", "open false"]);
}

#[test]
fn a_pick_of_an_item_that_is_gone_calls_nothing_and_still_closes() {
    fn app() -> Element {
        let items = use_signal(|| vec![MenuItem::new("A", |()| note("A called"))]);
        let state = use_state(items.into());
        use_hook(move || {
            state.open_list(None);
            state.select(5);
            note(format!("open {}", (state.open)()));
        });
        rsx! {}
    }
    assert_eq!(render(app), ["open false"]);
}

#[test]
fn opening_remembers_the_labels_and_the_highlight_and_closing_forgets_the_highlight() {
    fn app() -> Element {
        let items = use_signal(|| vec![item("A"), item("B")]);
        let state = use_state(items.into());
        use_hook(move || {
            state.open_list(Some(0));
            note(format!("{:?}", *state.opened_with.peek()));
            note(format!("{:?}", (state.highlighted)()));
            state.close();
            note(format!("{:?}", (state.highlighted)()));
            note(format!("open {}", (state.open)()));
        });
        rsx! {}
    }
    assert_eq!(
        render(app),
        ["[\"A\", \"B\"]", "Some(0)", "None", "open false"]
    );
}

#[test]
fn the_pointer_moving_from_one_row_to_the_next_ends_on_the_second() {
    fn app() -> Element {
        let items = use_signal(|| vec![item("A"), item("B")]);
        let state = use_state(items.into());
        use_hook(move || {
            state.open_list(None);
            state.hover(0);
            note(format!("{:?}", (state.highlighted)()));
            // Leave the first, enter the second, in that order.
            state.unhover(0);
            note(format!("{:?}", (state.highlighted)()));
            state.hover(1);
            note(format!("{:?}", (state.highlighted)()));
            // A late leave of a row that is no longer the highlighted one.
            state.unhover(0);
            note(format!("{:?}", (state.highlighted)()));
        });
        rsx! {}
    }
    assert_eq!(render(app), ["Some(0)", "None", "Some(1)", "Some(1)"]);
}

#[test]
fn labels_are_what_tells_two_item_lists_apart() {
    fn app() -> Element {
        use_hook(|| {
            let a = vec![item("A"), item("B")];
            let b = vec![item("A").active(true), item("B")];
            note(format!("{}", labels(&a) == labels(&b)));
            note(format!("{}", labels(&a) == labels(&[item("A")])));
        });
        rsx! {}
    }
    assert_eq!(
        render(app),
        ["true", "false"],
        "`active` is no change of rows, a missing item is"
    );
}
