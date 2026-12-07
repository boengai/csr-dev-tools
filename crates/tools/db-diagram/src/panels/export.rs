//! The three exports: SQL, Mermaid and TypeScript, each with what it generated
//! and a button to copy that.

use dioxus::prelude::*;
use logic_diagram::{DiagramEditor, SqlDialect, file_stem};
use persist::{HandoffChannel, publish};
use platform::tab::{ToolRoute, open};
use registry::ToolKey;
use ui::components::button::{Button, ButtonSize, ButtonVariant};
use ui::components::copy_button::CopyButton;

use super::{Dialect, SidePanel};
use crate::adapters::LocalStore;
use crate::session::Session;

/// What the editor generates from the diagram as it is.
fn generated(session: Session, generate: impl FnOnce(&DiagramEditor) -> String) -> String {
    // The signal is what redraws the panel when the diagram changes.
    session.document.read();
    session.read(generate)
}

#[component]
fn ExportPanel(
    title: &'static str,
    test_id: &'static str,
    /// What the output is, for the copy button's name.
    format: &'static str,
    empty: &'static str,
    value: String,
    controls: Option<Element>,
    action: Option<Element>,
) -> Element {
    let shown = if value.is_empty() {
        empty.to_owned()
    } else {
        value.clone()
    };
    rsx! {
        SidePanel {
            title,
            test_id,
            controls,
            footer: rsx! {
                div { class: "flex flex-wrap gap-2",
                    CopyButton { label: format, value }
                    if let Some(action) = action {
                        div { class: "grow", {action} }
                    }
                }
            },
            pre {
                class: "font-mono text-xs break-all whitespace-pre-wrap text-gray-300",
                "data-testid": "{test_id}-output",
                "{shown}"
            }
        }
    }
}

#[component]
pub(super) fn SqlExport() -> Element {
    let session = use_context::<Session>();
    let dialect = use_signal(|| SqlDialect::Postgresql);
    let value = generated(session, |editor| editor.to_sql(dialect()));
    let download = {
        let sql = value.clone();
        move |()| {
            let stem = file_stem(&session.document.peek().diagram_name);
            let name = format!("{stem}-{}.sql", dialect.peek().as_str());
            crate::files::save(&sql, "application/sql", &name);
        }
    };
    rsx! {
        ExportPanel {
            title: "SQL Export",
            test_id: "sql-panel",
            format: "SQL",
            empty: "-- Add tables and relationships to generate SQL",
            controls: rsx! {
                Dialect { dialect }
            },
            action: rsx! {
                Button {
                    variant: ButtonVariant::Primary,
                    size: ButtonSize::Small,
                    block: true,
                    disabled: value.is_empty(),
                    test_id: "download-sql-btn",
                    on_click: download,
                    "Download .sql"
                }
            },
            value,
        }
    }
}

/// Leaves the Mermaid text for Mermaid Renderer and opens it in a new tab.
/// Nothing is awaited, so a popup blocker lets the click open it.
fn open_in_renderer(mermaid: &str) {
    if publish(&LocalStore, HandoffChannel::MermaidRenderer, mermaid).is_err() {
        ui::primitives::toast::error(
            "Could not hand the diagram over: browser storage refused it.",
        );
        return;
    }
    if let Some(route) = ToolRoute::new(ToolKey::MermaidRenderer.as_str())
        && let Err(error) = open(&route)
    {
        dioxus::logger::tracing::warn!("{error}");
    }
}

#[component]
pub(super) fn MermaidExport() -> Element {
    let value = generated(use_context::<Session>(), DiagramEditor::to_mermaid);
    let text = value.clone();
    rsx! {
        ExportPanel {
            title: "Mermaid Export",
            test_id: "mermaid-panel",
            format: "Mermaid",
            empty: "%% Add tables and relationships to generate Mermaid ER syntax",
            action: rsx! {
                Button {
                    variant: ButtonVariant::Primary,
                    size: ButtonSize::Small,
                    block: true,
                    disabled: value.is_empty(),
                    test_id: "open-mermaid-renderer-btn",
                    on_click: move |()| open_in_renderer(&text),
                    "Open in Mermaid Renderer"
                }
            },
            value,
        }
    }
}

#[component]
pub(super) fn TypescriptExport() -> Element {
    let value = generated(use_context::<Session>(), DiagramEditor::to_typescript);
    rsx! {
        ExportPanel {
            title: "TypeScript Export",
            test_id: "typescript-panel",
            format: "TypeScript",
            empty: "// Add tables to generate TypeScript types",
            value,
        }
    }
}
