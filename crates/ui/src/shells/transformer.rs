//! `TransformerShell`, `main`'s `src/components/common/transformer/` (the
//! spec, `docs/ux/transformer.md`): input in one direction, output as you
//! type. Built so far: the `text` and `textarea` sources, and the `fields`
//! output. Each other kind lands in its own `ui(transformer)` PR (ADR-0038 §3).

mod output;
mod run;

use std::rc::Rc;

use dioxus::prelude::*;

use self::output::FieldsOutput;
use self::run::use_transform;
use crate::components::field_list::Field;
use crate::components::split_panel::SplitPanel;
use crate::components::text_field::{FieldKind, TextField};
use crate::components::tool_status::ToolStatus;
use crate::entry::{ToolView, Transformer};
use crate::frame::tool_frame::ToolFrame;

/// What a Transformer Tool hands its shell.
#[derive(Props, Clone)]
pub struct TransformerShellProps {
    pub title: String,
    pub description: Option<String>,
    /// The tile's button that opens the Tool.
    pub trigger_label: &'static str,
    pub source_label: String,
    /// A sample input.
    pub source_placeholder: String,
    /// Names the output, and its Copy and Download buttons.
    pub result_label: String,
    /// The empty state, phrased as an instruction ("Paste JSON to format it").
    pub result_placeholder: String,
    /// The output for a source that is not blank, or why there is none. The
    /// reason shows in the status slot, never in a toast.
    pub compute: fn(&str) -> Result<Vec<Field>, String>,
}

/// Two Tools never share a `compute`, so its address tells them apart.
impl PartialEq for TransformerShellProps {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::fn_addr_eq(self.compute, other.compute)
            && (&self.title, &self.description, self.trigger_label)
                == (&other.title, &other.description, other.trigger_label)
            && (&self.source_label, &self.source_placeholder)
                == (&other.source_label, &other.source_placeholder)
            && (&self.result_label, &self.result_placeholder)
                == (&other.result_label, &other.result_placeholder)
    }
}

impl ToolView<Transformer> {
    /// A Transformer Tool's view, its source a one-line `text` field.
    pub fn transformer(props: TransformerShellProps) -> Self {
        Self::with_source(FieldKind::Text, props)
    }

    /// A Transformer Tool's view whose source is a `textarea`, `main`'s
    /// `sourceKind: 'textarea'`: a field that fills the source pane
    /// and scrolls its text.
    pub fn transformer_textarea(props: TransformerShellProps) -> Self {
        Self::with_source(FieldKind::Textarea, props)
    }

    fn with_source(source: FieldKind, props: TransformerShellProps) -> Self {
        Self::new(rsx! {
            Shell { tool: props, source }
        })
    }
}

/// `TransformerShell`, named apart from its props: `#[component]` would
/// derive a second `TransformerShellProps` from the name.
#[component]
fn Shell(tool: TransformerShellProps, source: FieldKind) -> Element {
    let TransformerShellProps {
        title,
        description,
        trigger_label,
        source_label,
        source_placeholder,
        result_label,
        result_placeholder,
        compute,
    } = tool;
    let mut transform = use_transform(compute);
    let (fields, error) = match transform.output() {
        Ok(fields) => (fields, None),
        // A stale result beside an error would read as valid output.
        Err(error) => (Rc::from([]), Some(error)),
    };
    rsx! {
        ToolFrame {
            title,
            description,
            triggers: vec![trigger_label],
            // Clears the source and keeps the controls.
            on_reset: move |()| transform.reset(),
            div { class: "flex w-full grow flex-col gap-4",
                ToolStatus { error }
                SplitPanel {
                    input: rsx! {
                        TextField {
                            label: source_label,
                            name: "dialog-source",
                            placeholder: source_placeholder,
                            value: transform.source(),
                            on_input: move |value| transform.input(value),
                            kind: source,
                        }
                    },
                    output: rsx! {
                        FieldsOutput { label: result_label, placeholder: result_placeholder, fields }
                    },
                }
            }
        }
    }
}
