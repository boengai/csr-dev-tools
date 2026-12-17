use std::cell::{Cell, RefCell};
use std::rc::Rc;

use dioxus::core::{Mutation, NoOpMutations};

use super::*;
use crate::components::code_field::tests::settle;
use crate::primitives::modal_frame::stand_in::StandInBrowser;
use crate::test_support::click::{click, with_clicks};
use crate::test_support::templates::Templates;

#[derive(Clone, Default)]
struct World {
    open: Rc<Cell<bool>>,
    mounted: Rc<Cell<bool>>,
    log: Rc<RefCell<Vec<&'static str>>>,
}

#[component]
fn Links() -> Element {
    let world = use_context::<World>();
    use_hook(|| world.mounted.set(true));
    use_drop(move || world.mounted.set(false));
    rsx! { "the links" }
}

fn owner() -> Element {
    let world = use_context::<World>();
    rsx! {
        NavSheet {
            open: world.open.get(),
            label: "Tool navigation",
            on_close_request: move |()| world.log.borrow_mut().push("asked to close"),
            Links {}
        }
    }
}

fn set_open(dom: &mut VirtualDom, world: &World, open: bool) {
    world.open.set(open);
    dom.mark_dirty(ScopeId::APP);
    for _ in 0..3 {
        dom.render_immediate(&mut NoOpMutations);
    }
}

#[test]
fn a_closed_sheet_is_not_mounted_and_one_its_owner_closes_asks_nothing() {
    let world = World::default();
    let mut dom = VirtualDom::new(owner).with_root_context(world.clone());
    dom.rebuild_in_place();
    set_open(&mut dom, &world, false);
    assert!(!world.mounted.get(), "closed, its links are not rendered");

    set_open(&mut dom, &world, true);
    assert!(world.mounted.get(), "open, its links are rendered");

    set_open(&mut dom, &world, false);
    assert!(!world.mounted.get(), "closed again, they are gone");
    assert_eq!(*world.log.borrow(), Vec::<&str>::new());
}

/// The `nav` and the dialog are both named by the owner's label, and the close
/// button as on `main`.
#[test]
fn an_open_sheet_holds_a_named_nav_and_a_close_button() {
    let world = World::default();
    world.open.set(true);
    let mut dom = VirtualDom::new(owner).with_root_context(world);
    let mut found = Templates::default();
    dom.rebuild(&mut found);
    for _ in 0..3 {
        dom.render_immediate(&mut found);
    }
    assert!(found.tags.contains(&"dialog"), "{:?}", found.tags);
    assert!(found.tags.contains(&"nav"), "{:?}", found.tags);
    assert!(
        found
            .attributes
            .contains(&("aria-label", "Close navigation")),
        "{:?}",
        found.attributes
    );
    let named = |name: &str, value: &str| {
        found
            .set
            .iter()
            .any(|(set, to)| *set == name && to == value)
    };
    assert!(named("aria-label", "Tool navigation"), "{:?}", found.set);
    assert!(named("aria-labelledby", TITLE_ID), "{:?}", found.set);
    assert!(named("aria-describedby", "none"), "{:?}", found.set);
}

/// Of the open drawer's click listeners only the close button's asks to close:
/// a click in the panel, or on the dialog with no press on the backdrop first,
/// does not.
#[test]
fn the_close_button_asks_the_owner_to_close() {
    let world = World::default();
    world.open.set(true);
    let browser = StandInBrowser::default();
    let mut dom = VirtualDom::new(owner)
        .with_root_context(world.clone())
        .with_root_context(browser.clone());
    let mut edits = dom.rebuild_to_vec().edits;
    edits.extend(settle(&mut dom));
    browser.dialog_mounted(&dom);
    edits.extend(settle(&mut dom));
    let listeners: Vec<_> = edits
        .iter()
        .filter_map(|edit| match edit {
            Mutation::NewEventListener { name, id } if name == "click" => Some(*id),
            _ => None,
        })
        .collect();
    with_clicks(|| {
        for listener in listeners {
            click(&mut dom, listener);
        }
    });
    assert_eq!(*world.log.borrow(), ["asked to close"]);
}

mod insets;
