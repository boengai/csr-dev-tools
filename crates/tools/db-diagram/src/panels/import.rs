//! The two imports: SQL and JSON Schema, pasted into an editor.

use dioxus::prelude::*;
use logic_diagram::{DbmlError, SqlDialect};
use ui::components::button::{Button, ButtonSize, ButtonVariant};
use ui::primitives::checkbox::Checkbox;

use super::code::CodeBox;
use super::{Dialect, SidePanel};
use crate::session::Session;

/// What a press of "Import" does: nothing for a blank text, else the import.
pub(crate) fn submitted(
    text: &str,
    merge: bool,
    import: Callback<(String, bool), Vec<DbmlError>>,
) -> Option<Vec<DbmlError>> {
    (!text.trim().is_empty()).then(|| import.call((text.to_owned(), merge)))
}

/// What could not be read.
#[component]
pub(crate) fn Errors(test_id: &'static str, errors: Vec<DbmlError>) -> Element {
    if errors.is_empty() {
        return rsx! {};
    }
    rsx! {
        div { class: "mt-2 space-y-1", "data-testid": "{test_id}-errors",
            for (at, error) in errors.iter().enumerate() {
                p { key: "{at}", class: "text-[10px] text-error", "{error.message}" }
            }
        }
    }
}

#[component]
pub(crate) fn ImportPanel(
    title: &'static str,
    test_id: &'static str,
    placeholder: &'static str,
    #[props(default)] sql: bool,
    controls: Option<Element>,
    /// Imports the text, merged with the diagram or replacing it, and says what
    /// could not be read.
    import: Callback<(String, bool), Vec<DbmlError>>,
) -> Element {
    let mut text = use_signal(String::new);
    let mut merge = use_signal(|| false);
    let mut errors = use_signal(Vec::new);
    let blank = text.read().trim().is_empty();
    let submit = move |()| {
        let said = submitted(&text.peek(), *merge.peek(), import);
        if let Some(said) = said {
            errors.set(said);
        }
    };
    rsx! {
        SidePanel {
            title,
            test_id,
            controls,
            footer: rsx! {
                div { class: "flex flex-col gap-2",
                    label {
                        class: "flex items-center gap-2 text-[10px] text-gray-400",
                        r#for: "{test_id}-merge",
                        Checkbox {
                            checked: merge(),
                            id: "{test_id}-merge",
                            on_change: move |checked| merge.set(checked),
                        }
                        "Merge with existing (otherwise replaces)"
                    }
                    Button {
                        variant: ButtonVariant::Primary,
                        size: ButtonSize::Small,
                        block: true,
                        disabled: blank,
                        test_id: "{test_id}-submit",
                        on_click: submit,
                        "Import"
                    }
                }
            },
            CodeBox {
                name: "{test_id}-input",
                label: title,
                placeholder,
                height: "192px",
                sql,
                value: text,
                on_input: move |typed| text.set(typed),
            }
            Errors { test_id, errors: errors() }
        }
    }
}

#[component]
pub(super) fn SqlImport() -> Element {
    let session = use_context::<Session>();
    let dialect = use_signal(|| SqlDialect::Postgresql);
    let import = use_callback(move |(text, merge): (String, bool)| {
        session
            .edit(|editor| editor.import_from_sql(&text, *dialect.peek(), merge))
            .errors
    });
    rsx! {
        ImportPanel {
            title: "Import SQL",
            test_id: "import-sql-panel",
            placeholder: "Paste CREATE TABLE statements...",
            sql: true,
            controls: rsx! {
                Dialect { dialect }
            },
            import,
        }
    }
}

#[component]
pub(super) fn JsonSchemaImport() -> Element {
    let session = use_context::<Session>();
    let import = use_callback(move |(text, merge): (String, bool)| {
        session
            .edit(|editor| editor.import_from_json_schema(&text, merge))
            .errors
    });
    rsx! {
        ImportPanel {
            title: "Import JSON Schema",
            test_id: "import-json-schema-panel",
            placeholder: "Paste JSON Schema...",
            import,
        }
    }
}
