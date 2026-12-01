//! A mode switch, through the shell.

use dioxus::core::{AttributeValue, Mutation};

use super::super::CodecShell;
use super::*;
use crate::frame::presentation::ToolPresentation;
use crate::test_support::click::{click, click_listeners, with_clicks};

fn app() -> Element {
    let register_reset = use_callback(|_: Option<EventHandler<()>>| {});
    use_context_provider(|| ToolPresentation::Page { register_reset });
    rsx! {
        CodecShell { tool: props(SAVING), open: open_test as Open }
    }
}

/// The editor's undo history would bring back the other mode's text, and its
/// placeholder is read when it opens: each mode has an editor of its own.
#[test]
fn pressing_another_mode_mounts_an_editor_for_it() {
    let store = saved(&[]);
    let mut dom = VirtualDom::new(app);
    let listeners = click_listeners(&mut dom);
    // The buttons are not in the order the page draws them, so each is
    // pressed until the one that switches the mode has been.
    let mut edits = Vec::new();
    with_clicks(|| {
        for id in listeners {
            edits = click(&mut dom, id);
            if store.snapshot().contains_key(MODE_KEY) {
                break;
            }
        }
    });
    assert_eq!(
        store.snapshot()[MODE_KEY],
        r#""down""#,
        "not the mode button"
    );
    // A field draws its editor's element under an id of its own, set once as
    // it mounts: a field kept for the new mode sets none.
    let editors = edits.iter().filter(|edit| {
        matches!(
            edit,
            Mutation::SetAttribute {
                name: "id",
                value: AttributeValue::Text(id),
                ..
            } if id.ends_with("-editor")
        )
    });
    assert_eq!(editors.count(), 1, "the editor was kept: {edits:?}");
}
