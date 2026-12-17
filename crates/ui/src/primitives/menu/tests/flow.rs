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
fn a_pick_of_a_row_whose_item_has_been_replaced_calls_nothing_and_still_closes() {
    fn app() -> Element {
        let mut items = use_signal(|| {
            vec![
                MenuItem::new("A", |()| note("A called")),
                MenuItem::new("B", |()| note("B called")),
            ]
        });
        let state = use_state(items.into());
        use_hook(move || {
            state.open_list(Some(0));
            // The items are reordered before the menu has closed.
            items.set(vec![
                MenuItem::new("B", |()| note("B called")),
                MenuItem::new("A", |()| note("A called")),
            ]);
            state.select(0);
            note(format!("open {}", (state.open)()));
        });
        rsx! {}
    }
    assert_eq!(render(app), ["open false"]);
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

mod close_rules {
    use std::cell::RefCell;

    use dioxus::dioxus_core::NoOpMutations;

    use super::{item, note};
    use crate::primitives::menu::effects::use_effects;
    use crate::primitives::menu::state::use_state;
    use crate::primitives::menu::*;

    /// The menu's items and its `disabled`, as signals the test can write.
    type Inputs = (Signal<Vec<MenuItem>>, Signal<bool>);

    thread_local! {
        /// What the app hands the test to change it from outside.
        static INPUTS: RefCell<Option<Inputs>> = const { RefCell::new(None) };
    }

    fn app() -> Element {
        let items = use_signal(|| vec![item("A"), item("B")]);
        let disabled = use_signal(|| false);
        let state = use_state(items.into());
        use_effects(&state, disabled());
        use_hook(move || {
            INPUTS.with_borrow_mut(|inputs| *inputs = Some((items, disabled)));
            state.open_list(Some(0));
        });
        // The state's own signal is read after each render, once effects have run.
        note(format!("open {}", (state.open)()));
        rsx! {}
    }

    /// Renders the app open, changes one input and renders again: what the
    /// menu said after each render.
    fn after(change: impl FnOnce(&mut Signal<Vec<MenuItem>>, &mut Signal<bool>)) -> Vec<String> {
        super::super::NOTES.with_borrow_mut(Vec::clear);
        let mut dom = VirtualDom::new(app);
        drop(dom.rebuild_to_vec());
        let (mut items, mut disabled) = INPUTS.with_borrow(|inputs| inputs.expect("the app ran"));
        dom.in_scope(ScopeId::APP, || change(&mut items, &mut disabled));
        dom.render_immediate(&mut NoOpMutations);
        dom.render_immediate(&mut NoOpMutations);
        super::super::NOTES.with_borrow(Clone::clone)
    }

    #[test]
    fn changed_labels_close_an_open_menu() {
        let notes = after(|items, _| items.set(vec![item("A"), item("C")]));
        assert_eq!(
            notes.last().map(String::as_str),
            Some("open false"),
            "{notes:?}"
        );
    }

    #[test]
    fn disabling_closes_an_open_menu() {
        let notes = after(|_, disabled| disabled.set(true));
        assert_eq!(
            notes.last().map(String::as_str),
            Some("open false"),
            "{notes:?}"
        );
    }

    #[test]
    fn a_change_of_active_leaves_it_open() {
        let notes = after(|items, _| items.set(vec![item("A").active(true), item("B")]));
        assert_eq!(
            notes.last().map(String::as_str),
            Some("open true"),
            "{notes:?}"
        );
    }
}
