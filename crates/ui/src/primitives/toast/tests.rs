use std::cell::Cell;
use std::rc::Rc;

use dioxus::core::NoOpMutations;

use super::*;
use crate::primitives::dialog::Dialog;
use crate::primitives::stand_in::StandInBrowser;

#[derive(Clone, Default)]
struct Owner {
    open: Rc<Cell<bool>>,
    removed: Rc<Cell<bool>>,
}

fn app() -> Element {
    let owner = use_context::<Owner>();
    if owner.removed.get() {
        return rsx! {};
    }
    rsx! {
        Dialog {
            open: owner.open.get(),
            title: "Settings",
            on_close_request: move |()| {},
        }
    }
}

fn settle(dom: &mut VirtualDom) {
    for _ in 0..3 {
        dom.render_immediate(&mut NoOpMutations);
    }
}

fn rerender(dom: &mut VirtualDom) {
    dom.mark_dirty(ScopeId::APP);
    settle(dom);
}

fn drawn_in_a_modal(dom: &VirtualDom) -> bool {
    dom.in_scope(ScopeId::APP, || BOARD.read().host() != Host::Page)
}

/// A dialog the stand-in browser has shown.
fn open_dialog() -> (VirtualDom, Owner, StandInBrowser) {
    let (owner, browser) = (Owner::default(), StandInBrowser::default());
    owner.open.set(true);
    let mut dom = VirtualDom::new(app)
        .with_root_context(owner.clone())
        .with_root_context(browser.clone());
    dom.rebuild_in_place();
    settle(&mut dom);
    assert!(!drawn_in_a_modal(&dom), "not shown yet, so not a host");
    browser.dialog_mounted(&dom);
    settle(&mut dom);
    (dom, owner, browser)
}

#[test]
fn a_shown_modal_is_the_toast_host_until_its_exit_ends() {
    let (mut dom, owner, browser) = open_dialog();
    assert!(drawn_in_a_modal(&dom));

    owner.open.set(false);
    rerender(&mut dom);
    assert!(drawn_in_a_modal(&dom), "through the exit");

    browser.exit_ends(&dom);
    settle(&mut dom);
    assert!(!drawn_in_a_modal(&dom));
}

#[test]
fn a_modal_unmounted_while_open_hands_the_list_back() {
    let (mut dom, owner, _browser) = open_dialog();
    assert!(drawn_in_a_modal(&dom));

    owner.removed.set(true);
    rerender(&mut dom);
    assert!(!drawn_in_a_modal(&dom));
}

#[test]
fn success_and_error_each_add_a_toast_of_their_kind() {
    let mut dom = VirtualDom::new(VNode::empty);
    dom.rebuild_in_place();
    let toasts = dom.in_scope(ScopeId::APP, || {
        success("Copied to clipboard");
        error(String::from("Failed to read file"));
        BOARD
            .read()
            .newest_first()
            .map(|toast| (toast.kind, toast.message.clone()))
            .collect::<Vec<_>>()
    });
    assert_eq!(
        toasts,
        [
            (Kind::Error, "Failed to read file".to_owned()),
            (Kind::Success, "Copied to clipboard".to_owned()),
        ]
    );
}
