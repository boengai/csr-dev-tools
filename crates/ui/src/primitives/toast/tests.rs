use std::cell::Cell;
use std::rc::Rc;

use dioxus::core::{AttributeValue, Mutation, NoOpMutations};

mod events;
mod insets;
mod pointer;
mod swipe;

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
    rsx! {
        Toaster {}
        if !owner.removed.get() {
            Dialog {
                open: owner.open.get(),
                title: "Settings",
                on_close_request: move |()| {},
            }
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

/// What `settle` does, with the edits it makes.
fn settle_to_vec(dom: &mut VirtualDom) -> Vec<Mutation> {
    (0..3)
        .flat_map(|_| dom.render_immediate_to_vec().edits)
        .collect()
}

/// Whether `edits` draw a toast saying `message`. It is matched whole, so the
/// live node's "Notification " text does not count.
fn draws_a_toast(edits: &[Mutation], message: &str) -> bool {
    edits.iter().any(|edit| match edit {
        Mutation::CreateTextNode { value, .. } | Mutation::SetText { value, .. } => {
            value == message
        }
        _ => false,
    })
}

/// The `tabindex` values `edits` set. The region's and the list's never vary,
/// so they live in the template and are not listed: these are the toasts'.
fn tab_indexes(edits: &[Mutation]) -> Vec<AttributeValue> {
    edits
        .iter()
        .filter_map(|edit| match edit {
            Mutation::SetAttribute {
                name: "tabindex",
                value,
                ..
            } => Some(value.clone()),
            _ => None,
        })
        .collect()
}

/// The `class` values `edits` set on toasts. Only the toast's class varies
/// with its host, so the others live in the template.
fn toast_classes(edits: &[Mutation]) -> Vec<String> {
    edits
        .iter()
        .filter_map(|edit| match edit {
            Mutation::SetAttribute {
                name: "class",
                value: AttributeValue::Text(value),
                ..
            } if value.contains("popover") => Some(value.clone()),
            _ => None,
        })
        .collect()
}

/// Whether a toast drawn by `edits` takes the pointer. Not a hit test: no
/// layout runs here. What lets a click land on a toast over a modal's
/// backdrop, and not on the backdrop, is this class.
fn takes_the_pointer(edits: &[Mutation]) -> Vec<bool> {
    toast_classes(edits)
        .iter()
        .map(|class| {
            class
                .split_whitespace()
                .any(|name| name == "pointer-events-auto")
        })
        .collect()
}

/// Adds a success toast, and returns the edits that follow.
fn toast_in(dom: &mut VirtualDom, message: &'static str) -> Vec<Mutation> {
    dom.in_scope(ScopeId::APP, || success(message));
    settle_to_vec(dom)
}

fn drawn_in_a_modal(dom: &VirtualDom) -> bool {
    dom.in_scope(ScopeId::APP, || BOARD.read().host() != Host::Page)
}

/// A dialog the stand-in browser has shown.
fn open_dialog() -> (VirtualDom, Owner, StandInBrowser) {
    let (dom, owner, browser, _) = open_dialog_drawing();
    (dom, owner, browser)
}

/// A dialog the stand-in browser has shown, and the edits that drew the list in it.
fn open_dialog_drawing() -> (VirtualDom, Owner, StandInBrowser, Vec<Mutation>) {
    let (owner, browser) = (Owner::default(), StandInBrowser::default());
    owner.open.set(true);
    let mut dom = VirtualDom::new(app)
        .with_root_context(owner.clone())
        .with_root_context(browser.clone());
    dom.rebuild_in_place();
    settle(&mut dom);
    assert!(!drawn_in_a_modal(&dom), "not shown yet, so not a host");
    browser.dialog_mounted(&dom);
    let edits = settle_to_vec(&mut dom);
    (dom, owner, browser, edits)
}

#[test]
fn a_shown_modal_is_the_toast_host_until_its_exit_ends() {
    let (mut dom, owner, browser) = open_dialog();
    assert!(drawn_in_a_modal(&dom));
    let edits = toast_in(&mut dom, "Copied to clipboard");
    assert!(
        draws_a_toast(&edits, "Copied to clipboard"),
        "drawn in the modal: {edits:?}"
    );

    owner.open.set(false);
    rerender(&mut dom);
    assert!(drawn_in_a_modal(&dom), "through the exit");

    browser.exit_ends(&dom);
    let edits = settle_to_vec(&mut dom);
    assert!(!drawn_in_a_modal(&dom));
    assert!(
        draws_a_toast(&edits, "Copied to clipboard"),
        "drawn on the page again: {edits:?}"
    );
}

#[test]
fn a_modal_unmounted_while_open_hands_the_list_back() {
    let (mut dom, owner, _browser) = open_dialog();
    assert!(drawn_in_a_modal(&dom));
    let edits = toast_in(&mut dom, "Copied to clipboard");
    assert!(
        draws_a_toast(&edits, "Copied to clipboard"),
        "drawn in the modal: {edits:?}"
    );

    owner.removed.set(true);
    dom.mark_dirty(ScopeId::APP);
    let edits = settle_to_vec(&mut dom);
    assert!(!drawn_in_a_modal(&dom));
    assert!(
        draws_a_toast(&edits, "Copied to clipboard"),
        "drawn on the page: {edits:?}"
    );
}

#[test]
fn a_toast_is_a_tab_stop_on_the_page() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            Toaster {}
        }
    });
    dom.rebuild_in_place();
    let edits = toast_in(&mut dom, "Copied to clipboard");
    assert!(draws_a_toast(&edits, "Copied to clipboard"), "{edits:?}");
    assert_eq!(tab_indexes(&edits), [AttributeValue::Text("0".to_owned())]);
}

/// As on `main`, whose focus trap keeps focus out of the toasts.
#[test]
fn a_toast_in_a_modal_is_not_a_tab_stop() {
    let (mut dom, _owner, _browser) = open_dialog();
    let edits = toast_in(&mut dom, "Copied to clipboard");
    assert!(draws_a_toast(&edits, "Copied to clipboard"), "{edits:?}");
    assert_eq!(tab_indexes(&edits), [AttributeValue::Text("-1".to_owned())]);
}

/// Starts the exit of the toast showing `message`, and returns the edits that
/// follow.
fn dismiss(dom: &mut VirtualDom, message: &str) -> Vec<Mutation> {
    dom.in_scope(ScopeId::APP, || {
        let id = BOARD
            .read()
            .newest_first()
            .find(|toast| toast.message == message)
            .map(|toast| toast.id)
            .expect("showing");
        BOARD.write().dismiss(id);
    });
    settle_to_vec(dom)
}

/// Not focusable at all, so not even a script or a screen reader can put focus
/// on it: Safari sends no `focusout` when a focused node is removed, and the
/// region would hold every toast.
#[test]
fn a_toast_on_its_way_out_cannot_take_focus() {
    let mut page = VirtualDom::new(|| {
        rsx! {
            Toaster {}
        }
    });
    page.rebuild_in_place();
    toast_in(&mut page, "Copied to clipboard");
    let edits = dismiss(&mut page, "Copied to clipboard");
    assert_eq!(tab_indexes(&edits), [AttributeValue::None], "on the page");

    let (mut dom, _owner, _browser) = open_dialog();
    toast_in(&mut dom, "Copied to clipboard");
    let edits = dismiss(&mut dom, "Copied to clipboard");
    assert_eq!(tab_indexes(&edits), [AttributeValue::None], "in a modal");
}

/// With reduced motion it fades at once but stays its 200 ms, so a click
/// there goes to the backdrop under it. `main`'s fade ignores reduced motion.
#[test]
fn a_toast_leaving_a_modal_under_reduced_motion_lets_clicks_through() {
    let (mut dom, _owner, _browser) = open_dialog();
    let shown = toast_in(&mut dom, "Copied to clipboard");
    let rule = "motion-reduce:data-exiting:pointer-events-none";
    let has_rule = |class: &String| class.split_whitespace().any(|name| name == rule);
    assert!(toast_classes(&shown).iter().all(has_rule), "{shown:?}");
    let leaving = dismiss(&mut dom, "Copied to clipboard");
    assert!(
        leaving.iter().any(|edit| matches!(
            edit,
            Mutation::SetAttribute { name: "data-exiting", value: AttributeValue::Text(on), .. } if on == "true"
        )),
        "{leaving:?}"
    );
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

#[test]
fn f8_moves_focus_to_the_list_and_other_keys_do_not() {
    use platform::events::KeyDown;
    assert!(view::moves_to_the_list(&KeyDown::new("F8")));
    assert!(!view::moves_to_the_list(&KeyDown::new("F7")));
    assert!(!view::moves_to_the_list(&KeyDown::new("KeyF")));
}

/// What the `popover` attribute of the list is in `edits`.
fn popovers(edits: &[Mutation]) -> Vec<AttributeValue> {
    edits
        .iter()
        .filter_map(|edit| match edit {
            Mutation::SetAttribute {
                name: "popover",
                value,
                ..
            } => Some(value.clone()),
            _ => None,
        })
        .collect()
}

/// A dialog fades, scales and shifts as it opens and closes, and a descendant
/// goes with it, a `fixed` one too (#348). The top layer is drawn as if it were
/// a child of the root, so the list is in it while a modal hosts it. `main`'s
/// toast stays solid and still through both.
#[test]
fn the_list_in_a_modal_is_in_the_top_layer_and_on_the_page_it_is_not() {
    let mut page = VirtualDom::new(|| {
        rsx! {
            Toaster {}
        }
    });
    let edits = page.rebuild_to_vec().edits;
    assert!(
        !popovers(&edits).contains(&AttributeValue::Text("manual".to_owned())),
        "on the page: {edits:?}"
    );

    let (_dom, _owner, _browser, edits) = open_dialog_drawing();
    assert_eq!(
        popovers(&edits),
        [AttributeValue::Text("manual".to_owned())],
        "in a modal"
    );
}
