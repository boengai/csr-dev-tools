use std::cell::{Cell, RefCell};
use std::rc::Rc;

use dioxus::core::NoOpMutations;

use super::*;
use crate::primitives::stand_in::StandInBrowser;

#[derive(Clone, Default)]
struct World {
    open: Rc<Cell<bool>>,
    mounted: Rc<Cell<bool>>,
    log: Rc<RefCell<Vec<&'static str>>>,
}

#[component]
fn Body() -> Element {
    let world = use_context::<World>();
    use_hook(|| world.mounted.set(true));
    use_drop(move || world.mounted.set(false));
    rsx! { "the body" }
}

fn owner() -> Element {
    let world = use_context::<World>();
    let asked = world.clone();
    rsx! {
        Dialog {
            open: world.open.get(),
            title: "Settings",
            on_close_request: move |()| asked.log.borrow_mut().push("asked to close"),
            on_after_close: move |()| world.log.borrow_mut().push("after close"),
            Body {}
        }
    }
}

/// Renders the owner with a new `open`, then runs what that sets off.
fn set_open(dom: &mut VirtualDom, world: &World, open: bool) {
    world.open.set(open);
    dom.mark_dirty(ScopeId::APP);
    for _ in 0..3 {
        dom.render_immediate(&mut NoOpMutations);
    }
}

#[test]
fn a_closed_dialog_is_not_mounted_and_one_its_owner_closes_reports_nothing() {
    let world = World::default();
    let mut dom = VirtualDom::new(owner).with_root_context(world.clone());
    dom.rebuild_in_place();
    set_open(&mut dom, &world, false);
    assert!(!world.mounted.get(), "closed, its body is not rendered");

    set_open(&mut dom, &world, true);
    assert!(world.mounted.get(), "open, its body is rendered");

    set_open(&mut dom, &world, false);
    assert!(!world.mounted.get(), "closed again, its body is gone");
    assert_eq!(*world.log.borrow(), Vec::<&str>::new());
}

/// #306: the owner's `on_close_request` only logs, so it declines: `open`
/// stays `true`. The close it makes afterwards is its own, not the user's.
#[test]
fn a_dismissal_the_owner_declines_does_not_make_its_later_close_the_users() {
    let browser = StandInBrowser::default();
    let world = World::default();
    world.open.set(true);
    let mut dom = VirtualDom::new(owner)
        .with_root_context(world.clone())
        .with_root_context(browser.clone());
    dom.rebuild_in_place();
    for _ in 0..3 {
        dom.render_immediate(&mut NoOpMutations);
    }
    browser.dialog_mounted(&dom);
    for _ in 0..3 {
        dom.render_immediate(&mut NoOpMutations);
    }

    browser.user_dismisses(&dom);
    for _ in 0..3 {
        dom.render_immediate(&mut NoOpMutations);
    }
    assert_eq!(*world.log.borrow(), ["asked to close"]);

    set_open(&mut dom, &world, false);
    browser.exit_ends(&dom);
    for _ in 0..3 {
        dom.render_immediate(&mut NoOpMutations);
    }
    assert_eq!(
        *world.log.borrow(),
        ["asked to close"],
        "no `after close`: the user's request was declined"
    );
}

mod insets;
