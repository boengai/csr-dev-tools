//! [`FieldList`], `main`'s `FieldList.tsx`: the `fields` output.

use std::rc::Rc;

use dioxus::prelude::*;

use crate::components::copy_button::CopyButton;

/// One label/value row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Field {
    pub label: String,
    /// Shown as it is, line breaks and all.
    pub value: String,
    /// Whether the row has a Copy button for its value.
    pub copy: bool,
    /// What Copy takes when it is not what the row shows, as the JWT Decoder's
    /// payload shows readable dates and copies the raw JSON.
    pub copy_value: Option<String>,
}

impl Field {
    /// A row with a Copy button for its value.
    pub fn new(label: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            value: value.into(),
            copy: true,
            copy_value: None,
        }
    }

    /// The same row whose Copy takes `value`, not what the row shows.
    #[must_use]
    pub fn copying(self, value: impl Into<String>) -> Self {
        Self {
            copy_value: Some(value.into()),
            ..self
        }
    }

    /// What Copy takes: the value the row shows unless it was given another.
    #[must_use]
    pub fn copied(&self) -> &str {
        self.copy_value.as_deref().unwrap_or(&self.value)
    }

    /// The same row without its Copy button: a value to read, not to paste.
    #[must_use]
    pub fn without_copy(self) -> Self {
        Self {
            copy: false,
            ..self
        }
    }
}

/// Label/value rows, each with a Copy button named by its label unless the
/// row has none.
#[component]
pub(crate) fn FieldList(fields: Rc<[Field]>) -> Element {
    rsx! {
        dl { class: "flex min-h-0 grow flex-col gap-3 overflow-y-auto",
            // Labels may repeat, as two query parameters of one name do.
            for (index, field) in fields.iter().enumerate() {
                div {
                    key: "{index}-{field.label}",
                    class: "flex flex-col gap-1",
                    dt { class: "flex min-h-8 items-center gap-1 text-body-xs font-medium text-gray-500",
                        span { "{field.label}" }
                        if field.copy {
                            CopyButton {
                                label: field.label.clone(),
                                value: field.copied().to_owned(),
                            }
                        }
                    }
                    dd { class: "rounded-sm border border-gray-800 bg-gray-950 p-2 font-mono text-body-sm break-all whitespace-pre-wrap text-gray-200",
                        "{field.value}"
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests;
