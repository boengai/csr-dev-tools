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
        row(
            self.pickers,
            transform,
            use_handlers(transform, self.pickers),
        )
    }
}

/// The row, drawn over `handlers`.
fn row(pickers: Pickers, transform: Transform, handlers: Handlers) -> Element {
    let Pickers { date, time, now } = pickers;
    rsx! {
        div { class: "flex flex-wrap items-end gap-4",
            {picker_field(date, transform, handlers.on_date, handlers.date_drawn)}
            {picker_field(time, transform, handlers.on_time, handlers.time_drawn)}
            Button {
                size: ButtonSize::Small,
                variant: ButtonVariant::Primary,
                on_click: handlers.on_now,
                "{now.label}"
            }
        }
    }
}

/// What the row does with a pick and a press, and how often each field has been
/// drawn anew.
#[derive(Clone, Copy)]
struct Handlers {
    on_date: Callback<String>,
    on_time: Callback<String>,
    on_now: Callback<()>,
    date_drawn: Signal<u32>,
    time_drawn: Signal<u32>,
}

/// One handler each for the shell's life: fresh ones on every redraw, which a
/// keystroke in the source makes, would stay allocated until the Tool closes.
fn use_handlers(transform: Transform, pickers: Pickers) -> Handlers {
    let date_drawn = use_signal(|| 0);
    let time_drawn = use_signal(|| 0);
    Handlers {
        on_date: use_callback(move |value: String| {
            pick_in(transform, pickers.date.write, &value, date_drawn);
        }),
        on_time: use_callback(move |value: String| {
            pick_in(transform, pickers.time.write, &value, time_drawn);
        }),
        on_now: use_callback(move |()| press_in(transform, pickers.now, [date_drawn, time_drawn])),
        date_drawn,
        time_drawn,
    }
}

/// One field, showing the source as it is now. A new key has the page draw it
/// anew, which is how a value the field has been given and the source does not
/// hold is taken back.
fn picker_field(
    picker: Picker,
    transform: Transform,
    on_input: Callback<String>,
    drawn: Signal<u32>,
) -> Element {
    let Picker {
        label,
        name,
        field_type,
        show,
        ..
    } = picker;
    rsx! {
        TextField {
            key: "{drawn}",
            label,
            name,
            placeholder: String::new(),
            field_type,
            value: show(&transform.source()),
            on_input,
        }
    }
}

/// A press of the button, which `press` takes or not. A source it gives is
/// shown in both fields, drawn anew: a field the user cleared would otherwise
/// stay blank where the source shows what it showed before.
fn press_in(transform: Transform, button: SourceButton, fields: [Signal<u32>; 2]) {
    if press(transform, button) {
        for mut drawn in fields {
            drawn += 1;
        }
    }
}

/// A press of the button: the source it gives, or the source as it is when
/// there is none. It says whether it gave one.
fn press(mut transform: Transform, button: SourceButton) -> bool {
    let Some(source) = (button.source)() else {
        return false;
    };
    transform.replace(source);
    true
}

/// A pick, which `pick` takes or not. A value that makes no source, but is one
/// (a date `Date` cannot hold) is not left in the field: the field is drawn
/// anew, showing the source's own text. A cleared field is left as it is, for
/// it is a date or a time being typed, which the browser keeps in segments.
fn pick_in(
    transform: Transform,
    write: fn(&str, &str) -> Option<String>,
    value: &str,
    mut drawn: Signal<u32>,
) {
    if !pick(transform, write, value) && !value.is_empty() {
        drawn += 1;
    }
}

/// A pick: it writes over the source as it is now, not as it was when the field
/// was drawn. It says whether it wrote one.
fn pick(mut transform: Transform, write: fn(&str, &str) -> Option<String>, value: &str) -> bool {
    if value.is_empty() {
        return false;
    }
    let Some(source) = write(&transform.source(), value) else {
        return false;
    };
    transform.replace(source);
    true
}

#[cfg(test)]
mod tests;
