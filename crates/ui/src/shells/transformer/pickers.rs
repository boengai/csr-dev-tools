//! A date field, a time field and a button that sets the source, `main`'s
//! `renderControls` for Unix Timestamp: the fields show what the source holds
//! and a pick writes a new source into it, which runs the Tool at once
//! (`setFieldsImmediate({ source })`).
//!
//! A Tool's module holds the row only if the Tool has one: the shell reaches it
//! through the Tool's [`Controls`], as it does a choice. Nothing is chosen, so
//! the row has no value of its own to keep.

use dioxus::prelude::*;

use super::controls::Controls;
use super::run::Transform;
use super::source_button::SourceButton;
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::text_field::{FieldType, TextField};

/// A field of the row that shows the source and can write it.
#[derive(Clone, Copy)]
pub struct Picker {
    pub label: &'static str,
    /// The input's `name`, which the specs find it by.
    pub name: &'static str,
    pub field_type: FieldType,
    /// What the field shows for the source, or `""` when the source has
    /// nothing to show there (blank, or not valid).
    pub show: fn(&str) -> String,
    /// The source a picked value makes, over the source as it is now, or
    /// `None` to leave the source as it is. It is not asked for an empty value:
    /// a field that has been cleared writes nothing.
    pub write: fn(&str, &str) -> Option<String>,
}

/// What a Tool's pickers row holds: two fields, then a button.
#[derive(Clone, Copy)]
pub struct Pickers {
    pub date: Picker,
    pub time: Picker,
    /// Sets the source, as the source button does, in the same row.
    pub now: SourceButton,
}

/// The row, with the label of the output it names.
pub(super) struct PickersRow {
    pub(super) pickers: Pickers,
    pub(super) result_label: String,
}

impl Controls for PickersRow {
    fn initial(&self) -> String {
        String::new()
    }

    fn label(&self, _: &str) -> String {
        self.result_label.clone()
    }

    fn draw(&self, transform: Transform) -> Element {
        let Pickers { date, time, now } = self.pickers;
        rsx! {
            div { class: "flex flex-wrap items-end gap-4",
                {picker_field(date, transform)}
                {picker_field(time, transform)}
                Button {
                    size: ButtonSize::Small,
                    variant: ButtonVariant::Primary,
                    on_click: move |()| press(transform, now),
                    "{now.label}"
                }
            }
        }
    }
}

/// One field, showing the source as it is now.
fn picker_field(picker: Picker, transform: Transform) -> Element {
    let Picker {
        label,
        name,
        field_type,
        show,
        write,
    } = picker;
    rsx! {
        TextField {
            label,
            name,
            placeholder: String::new(),
            field_type,
            value: show(&transform.source()),
            on_input: move |value: String| pick(transform, write, &value),
        }
    }
}

/// A press of the button: the source it gives, or the source as it is when
/// there is none.
fn press(mut transform: Transform, button: SourceButton) {
    if let Some(source) = (button.source)() {
        transform.replace(source);
    }
}

/// A pick: it writes over the source as it is now, not as it was when the field
/// was drawn.
fn pick(mut transform: Transform, write: fn(&str, &str) -> Option<String>, value: &str) {
    if value.is_empty() {
        return;
    }
    if let Some(source) = write(&transform.source(), value) {
        transform.replace(source);
    }
}

#[cfg(test)]
mod tests;
