//! The second code field the shell draws under the source, for a Tool that
//! has one.

use dioxus::core::{AttributeValue, Mutation};
use serde::{Deserialize, Serialize};

use super::*;
use crate::frame::presentation::ToolPresentation;
use crate::shells::transformer::second::{SecondSource, TransformerSecondShellProps};

/// What a test's Tool saves: the source and the second input.
#[derive(Default, Deserialize, Serialize)]
struct Pair {
    schema: String,
    source: String,
}

impl Stored for Pair {
    fn restored(self) -> (String, Option<String>) {
        (self.source, Some(self.schema))
    }

    fn of(source: &str, choice: &str) -> Self {
        Self {
            schema: choice.to_owned(),
            source: source.to_owned(),
        }
    }
}

fn props() -> TransformerSecondShellProps {
    TransformerSecondShellProps {
        title: "T".to_owned(),
        description: None,
        trigger_label: "Go",
        source_label: "Data".to_owned(),
        source_placeholder: String::new(),
        result_label: "R".to_owned(),
        result_placeholder: String::new(),
        second: SecondSource {
            label: "Schema",
            name: "dialog-source-schema",
            placeholder: "{}",
        },
        notices: |_| vec!["ok".to_owned()],
        compute: |source, second| Ok(format!("{source}{second}")),
    }
}

fn app() -> Element {
    let register_reset = use_callback(|_: Option<EventHandler<()>>| {});
    use_context_provider(|| ToolPresentation::Page { register_reset });
    ToolView::transformer_code_second_saved::<Pair>(props(), registry::StorageKey::TEXT_SORT_DEDUPE)
        .into_element()
}

/// The two editors are found by their names, which `main`'s specs use.
#[test]
fn the_shell_draws_the_source_and_then_the_second_input() {
    let test_ids: Vec<String> = VirtualDom::new(app)
        .rebuild_to_vec()
        .edits
        .into_iter()
        .filter_map(|edit| match edit {
            Mutation::SetAttribute {
                name: "data-testid",
                value: AttributeValue::Text(id),
                ..
            } => Some(id),
            _ => None,
        })
        .collect();
    let editors: Vec<&str> = test_ids
        .iter()
        .map(String::as_str)
        .filter(|id| id.starts_with("code-input-"))
        .collect();
    assert_eq!(
        editors,
        [
            "code-input-dialog-source",
            "code-input-dialog-source-schema"
        ]
    );
}

/// A Tool with a second input is not one without, so the shell redraws.
#[test]
fn a_tool_with_a_second_input_differs_from_one_without() {
    let with = Tool::from(props());
    let without = Tool {
        second: None,
        ..Tool::from(props())
    };
    assert!(with == Tool::from(props()));
    assert!(with != without);
}
