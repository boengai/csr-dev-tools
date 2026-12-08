//! The diagram as DBML, edited: the diagram takes what is typed 500 ms after
//! the last key.

use std::time::Duration;

use dioxus::prelude::*;
use logic_diagram::DiagramEditor;
use platform::timers::Timeout;
use ui::components::button::{Button, ButtonSize, ButtonVariant};
use ui::components::copy_button::CopyButton;

use super::SidePanel;
use super::code::CodeBox;
use crate::session::Session;

const APPLY_AFTER: Duration = Duration::from_millis(500);

const PLACEHOLDER: &str = "// Define your schema in DBML\n\nTable users {\n  id serial [pk]\n  name varchar [not null]\n}";

#[component]
pub(super) fn DbmlPanel() -> Element {
    let session = use_context::<Session>();
    let text = use_memo(move || session.document.read().dbml_text.clone());
    // Dropped with the panel, which cancels it, as `main` cancels its own.
    let mut waiting = use_signal(|| None::<Timeout>);
    let apply = use_callback(move |()| {
        session.edit(|editor| {
            editor.apply_dbml_now();
        });
    });
    let typed = move |typed: String| {
        session.edit(|editor| editor.set_dbml_text(&typed));
        waiting.set(Timeout::start(APPLY_AFTER, move || apply.call(())).ok());
    };
    let document = session.document.read();
    rsx! {
        SidePanel {
            title: "DBML Editor",
            test_id: "dbml-panel",
            wide: true,
            footer: rsx! {
                div { class: "flex gap-2",
                    CopyButton { label: "DBML", value: text() }
                    div { class: "grow",
                        Button {
                            variant: ButtonVariant::Primary,
                            size: ButtonSize::Small,
                            block: true,
                            test_id: "dbml-sync-btn",
                            on_click: move |()| {
                                // The sync takes the typed text's place, so it is
                                // not read into the diagram afterwards.
                                waiting.set(None);
                                session.edit(DiagramEditor::sync_dbml_from_diagram);
                            },
                            "Sync from Diagram"
                        }
                    }
                }
            },
            CodeBox {
                name: "dbml-editor",
                label: "DBML schema",
                placeholder: PLACEHOLDER,
                height: "100%",
                value: text,
                on_input: typed,
            }
            if !document.dbml_errors.is_empty() {
                div {
                    class: "mt-2 max-h-24 space-y-1 overflow-auto",
                    "data-testid": "dbml-errors",
                    for (at, error) in document.dbml_errors.iter().enumerate() {
                        p { key: "{at}", class: "text-[10px] text-error",
                            "Line {error.line}: {error.message}"
                        }
                    }
                }
            }
        }
    }
}
