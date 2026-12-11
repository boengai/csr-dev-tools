//! What the dialog draws, in the order `main` lays it out: the toolbar, the
//! status, the schema beside the source, a divider, and the result.

use dioxus::prelude::*;
use platform::file::FileRef;
use ui::components::code_field::CodeField;
use ui::components::textarea_field::TextareaField;
use ui::components::tool_status::ToolStatus;
use ui::shells::file_processor::Picker;

use crate::codec::Action;
use crate::parts::{Format, MessageType, Output, ResultRow};

/// The whole dialog for a state. What the visitor does is told to the handlers,
/// and the owner gives back a new state.
#[component]
pub(crate) fn Screen(
    action: Action,
    schema: String,
    source: String,
    format: String,
    names: Vec<String>,
    message_type: String,
    error: Option<String>,
    result: Option<String>,
    current: bool,
    on_schema: EventHandler<String>,
    on_source: EventHandler<String>,
    on_format: EventHandler<String>,
    on_type: EventHandler<String>,
    on_files: Callback<Vec<FileRef>>,
    on_download: EventHandler<()>,
    on_fault: EventHandler<String>,
) -> Element {
    let encode = action == Action::Encode;
    let row = rsx! {
        ResultRow {
            padded: encode,
            action,
            result: result.clone(),
            current,
            on_download,
        }
    };
    rsx! {
        div { class: "flex w-full grow flex-col gap-4",
            div { class: "flex flex-col gap-6 tablet:flex-row",
                div { class: "flex flex-1 flex-col justify-center gap-2",
                    MessageType {
                        action,
                        names: names.clone(),
                        value: message_type,
                        on_type,
                    }
                }
                div { class: "w-px" }
                div { class: "flex flex-1 items-center gap-2",
                    if !encode {
                        Format {
                            label: "Input Format",
                            value: format.clone(),
                            on_format,
                        }
                    }
                    Picker {
                        label: action.upload_label(),
                        name: action.upload_name(),
                        accept: action.upload_accept(),
                        on_files,
                    }
                }
            }
            ToolStatus { error }
            Editors {
                action,
                schema,
                source,
                on_schema,
                on_source,
                on_fault,
            }
            div { class: "border-t-2 border-dashed border-gray-900" }
            if encode && !names.is_empty() {
                div { class: "flex flex-col gap-2",
                    {row.clone()}
                    Format { label: "", value: format, on_format }
                }
            }
            div { "aria-live": "polite", class: "flex min-h-0 flex-col gap-2",
                if !encode {
                    {row}
                }
                Output { action, result }
            }
        }
    }
}

/// The schema beside the source: two panes, stacked below tablet width. The
/// code fields have no label on `main` (an `aria-label` only): each label
/// stays, for assistive technology, and is hidden around its field.
#[component]
fn Editors(
    action: Action,
    schema: String,
    source: String,
    on_schema: EventHandler<String>,
    on_source: EventHandler<String>,
    on_fault: EventHandler<String>,
) -> Element {
    let pane = "flex min-h-0 min-w-0 flex-1 flex-col gap-2";
    rsx! {
        div { class: "flex size-full grow flex-col gap-6 tablet:flex-row",
            div { class: pane,
                div { class: "flex min-h-0 w-full grow flex-col [&_label]:sr-only",
                    CodeField {
                        label: "Proto schema input",
                        name: "proto-schema",
                        placeholder: "Paste your .proto definition here...",
                        value: schema,
                        on_input: on_schema,
                        on_fault,
                    }
                }
            }
            div { class: "border-t-2 border-dashed border-gray-900 tablet:border-t-0 tablet:border-l-2" }
            div { class: pane,
                match action {
                    Action::Encode => rsx! {
                        div { class: "flex min-h-0 w-full grow flex-col [&_label]:sr-only",
                            CodeField {
                                label: "JSON input",
                                name: "dialog-source",
                                placeholder: action.source_placeholder(),
                                value: source,
                                on_input: on_source,
                                on_fault,
                            }
                        }
                    },
                    Action::Decode => rsx! {
                        TextareaField {
                            label: "",
                            name: "dialog-source",
                            placeholder: action.source_placeholder(),
                            value: source,
                            on_input: on_source,
                            rows: 12,
                        }
                    },
                }
            }
        }
    }
}
