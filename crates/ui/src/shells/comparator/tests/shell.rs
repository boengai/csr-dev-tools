//! The shell as a Tool mounts it.

use super::super::{Comparator, ComparatorShellProps, ToolView};
use super::*;
use crate::components::code_field::tests::settle;
use crate::frame::presentation::ToolPresentation;

fn props() -> ComparatorShellProps {
    ComparatorShellProps {
        title: "Text Diff Checker".to_owned(),
        description: Some("Compare two texts".to_owned()),
        trigger_label: "Compare",
        original_placeholder: "Paste original text here...".to_owned(),
        modified_placeholder: "Paste modified text here...".to_owned(),
        compute,
    }
}

fn app() -> Element {
    let register_reset = use_callback(|_: Option<EventHandler<()>>| {});
    use_context_provider(|| ToolPresentation::Page { register_reset });
    ToolView::<Comparator>::comparator_saved(props(), registry::StorageKey::TEXT_DIFF)
        .into_element()
}

fn texts() -> Vec<String> {
    let mut vdom = VirtualDom::new(app);
    let mut edits = vdom.rebuild_to_vec().edits;
    edits.extend(settle(&mut vdom));
    edits
        .into_iter()
        .filter_map(|edit| match edit {
            dioxus::core::Mutation::CreateTextNode { value, .. }
            | dioxus::core::Mutation::SetText { value, .. } => Some(value),
            _ => None,
        })
        .collect()
}

/// A bridge that did not load is no input error, but it is why the Tool has
/// nothing to type in: the status slot says so, and no toast does.
#[test]
fn a_field_whose_bridge_does_not_load_says_so_in_the_status_slot() {
    assert!(
        texts()
            .iter()
            .any(|text| text == "no browser to load a bridge in"),
        "{:?}",
        texts()
    );
}

/// The page's own heading is the title: the shell draws the description under
/// it, the status slot, and the output with its empty state.
#[test]
fn the_shell_draws_the_description_and_the_output_with_its_empty_state() {
    let texts = texts();
    for expected in [
        "Compare two texts",
        "Original",
        "Modified",
        "Paste text into Original and Modified to see the differences",
    ] {
        assert!(
            texts.iter().any(|text| text == expected),
            "{expected}: {texts:?}"
        );
    }
}
