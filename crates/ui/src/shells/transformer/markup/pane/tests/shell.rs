//! The `markup` output through the whole shell, around a Tool that makes it.

use dioxus::core::{ElementId, Mutation};
use dioxus::prelude::*;

use super::PAYLOAD;
use crate::frame::presentation::ToolPresentation;
use crate::shells::transformer::source::{Source, text_source};
use crate::shells::transformer::tool::Tool;
use crate::shells::transformer::{SourceButton, TransformerMarkupShellProps, TransformerShell};
use crate::test_support::click::{click, with_clicks};

#[expect(
    clippy::unnecessary_wraps,
    reason = "a SourceButton's source is a function of this type"
)]
fn given() -> Option<String> {
    Some(PAYLOAD.to_owned())
}

fn app() -> Element {
    let register_reset = use_callback(|_: Option<EventHandler<()>>| {});
    use_context_provider(|| ToolPresentation::Page { register_reset });
    let tool = Tool::from(TransformerMarkupShellProps {
        title: "T".to_owned(),
        description: None,
        trigger_label: "Go",
        source_label: "S".to_owned(),
        source_placeholder: String::new(),
        result_label: "Preview".to_owned(),
        result_placeholder: "Type something".to_owned(),
        // A Tool hands over its markup as it is: the shell sanitises it.
        compute: |source| Ok(source.to_owned()),
    })
    .with_source_button(SourceButton {
        label: "Give",
        source: given,
    });
    rsx! {
        TransformerShell { tool, source: text_source as Source, storage: None }
    }
}

/// The click listeners `edits` set.
fn listeners(edits: &[Mutation]) -> Vec<ElementId> {
    edits
        .iter()
        .filter_map(|edit| match edit {
            Mutation::NewEventListener { name, id } if *name == "click" => Some(*id),
            _ => None,
        })
        .collect()
}

/// The text nodes `edits` create, and whether any sets markup as HTML.
fn written(edits: &[Mutation]) -> (Vec<&str>, bool) {
    let texts = edits
        .iter()
        .filter_map(|edit| match edit {
            Mutation::CreateTextNode { value, .. } => Some(value.as_str()),
            _ => None,
        })
        .collect();
    let html = edits.iter().any(|edit| {
        matches!(
            edit,
            Mutation::SetAttribute {
                name: "dangerous_inner_html",
                ..
            }
        )
    });
    (texts, html)
}

/// A Tool's markup runs through the shell to the pane. Before it there is the
/// placeholder. After it, with no bridge to sanitise it, there is an error,
/// and the markup is written nowhere as HTML.
#[test]
fn a_tools_markup_reaches_the_page_only_through_the_bridge() {
    let mut dom = VirtualDom::new(app);
    let first = dom.rebuild_to_vec().edits;
    assert!(written(&first).0.contains(&"Type something"));
    let mut after = Vec::new();
    with_clicks(|| {
        for id in listeners(&first) {
            let edits = click(&mut dom, id);
            if written(&edits)
                .0
                .iter()
                .any(|text| text.contains("could not be made"))
            {
                after = edits;
                break;
            }
        }
    });
    let (texts, html) = written(&after);
    assert!(
        texts
            .iter()
            .any(|text| text.starts_with("The preview could not be made")),
        "{texts:?}"
    );
    assert!(!html);
    // The source field holds the Tool's markup as its own text. The pane
    // shows none of it.
    assert!(
        texts.iter().all(|text| !text.contains("<script")),
        "{texts:?}"
    );
}
