//! What the field draws, and how it reports a bridge that does not load.

use std::cell::RefCell;
use std::rc::Rc;
use std::task::{Context, Poll, Waker};

use dioxus::core::{AttributeValue, Mutation};

use super::*;

/// The attributes `app` sets, as `(name, value)`. Ones that never vary
/// live in the template and are not listed.
fn attributes(app: fn() -> Element) -> Vec<(&'static str, AttributeValue)> {
    VirtualDom::new(app)
        .rebuild_to_vec()
        .edits
        .into_iter()
        .filter_map(|edit| match edit {
            Mutation::SetAttribute { name, value, .. } => Some((name, value)),
            _ => None,
        })
        .collect()
}

fn text(value: &str) -> AttributeValue {
    AttributeValue::Text(value.to_owned())
}

/// What `attribute` is set to, in order.
fn values(set: &[(&str, AttributeValue)], attribute: &str) -> Vec<AttributeValue> {
    set.iter()
        .filter(|(name, _)| *name == attribute)
        .map(|(_, value)| value.clone())
        .collect()
}

fn field() -> Element {
    rsx! {
        CodeField {
            label: "JSON Input",
            name: "dialog-source",
            placeholder: "Paste JSON",
            value: "[1]",
            on_input: move |_| {},
            on_fault: move |_| {},
        }
    }
}

/// The specs find the editor by this id, as they do on `main`.
#[test]
fn the_editor_is_found_by_its_test_id() {
    assert_eq!(
        values(&attributes(field), "data-testid"),
        [text("code-input-dialog-source")]
    );
}

/// The label names the textbox, as `main` does: `for` the id the textbox
/// takes, and, since a `contenteditable` is no labelable element, through
/// `aria-labelledby` on the label's own id.
#[test]
fn the_label_is_for_the_field_and_has_an_id_of_its_own() {
    let set = attributes(field);
    let named = values(&set, "for");
    let [AttributeValue::Text(id)] = named.as_slice() else {
        panic!("the label is for one field: {set:?}");
    };
    assert_eq!(
        values(&set, "id"),
        [text(&format!("{id}-label")), text(&format!("{id}-editor"))]
    );
}

/// The options the bridge is given make the textbox that label names.
#[test]
fn the_textbox_takes_the_field_s_id_and_the_label_s() {
    let options = editor::options("field-3", "Paste JSON", "[1]".to_owned());
    assert_eq!(options.id.as_deref(), Some("field-3"));
    assert_eq!(options.aria_labelledby.as_deref(), Some("field-3-label"));
    assert_eq!(options.placeholder.as_deref(), Some("Paste JSON"));
    assert_eq!(options.doc, "[1]");
}

/// Two fields on a page must not draw in each other's element.
#[test]
fn two_fields_have_their_own_ids() {
    let set = attributes(|| {
        rsx! {
            {field()}
            {field()}
        }
    });
    let ids = values(&set, "id");
    assert_eq!(ids.len(), 4, "a label and an editor, twice: {ids:?}");
    assert!(
        ids.iter()
            .enumerate()
            .all(|(at, id)| !ids[..at].contains(id)),
        "{ids:?}"
    );
}

/// Runs what the page has queued: its effects, and the tasks they spawned. The
/// host has no browser to wait on, so a few turns finish them. Returns the edits
/// they made.
pub(crate) fn settle(vdom: &mut VirtualDom) -> Vec<Mutation> {
    let mut context = Context::from_waker(Waker::noop());
    let mut edits = Vec::new();
    for _ in 0..4 {
        edits.extend(vdom.render_immediate_to_vec().edits);
        // Pending when it has nothing left to do, which is as good as ready here.
        match std::pin::pin!(vdom.wait_for_work()).poll(&mut context) {
            Poll::Ready(()) | Poll::Pending => {}
        }
    }
    edits
}

/// Without a browser the bridge cannot load: the field says so to its Tool, and
/// draws nothing in its place.
#[test]
fn a_bridge_that_does_not_load_is_a_fault() {
    #[derive(Clone, Default)]
    struct Faults(Rc<RefCell<Vec<String>>>);
    let faults = Faults::default();
    let mut vdom = VirtualDom::new(|| {
        let faults = use_context::<Faults>();
        rsx! {
            CodeField {
                label: "JSON Input",
                name: "dialog-source",
                placeholder: "",
                value: "",
                on_input: move |_| {},
                on_fault: move |message| faults.0.borrow_mut().push(message),
            }
        }
    })
    .with_root_context(faults.clone());
    vdom.rebuild_in_place();
    settle(&mut vdom);
    assert_eq!(
        *faults.0.borrow(),
        ["no browser to load a bridge in".to_owned()]
    );
}
