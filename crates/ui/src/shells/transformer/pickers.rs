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
            {picker_field(date, transform, handlers.on_date, handlers.date)}
            {picker_field(time, transform, handlers.on_time, handlers.time)}
            Button {
                size: ButtonSize::Small,
                variant: ButtonVariant::Primary,
                on_click: handlers.on_now,
                "{now.label}"
            }
        }
    }
}

/// What the row does with a pick and a press, and when each field is drawn
/// anew.
#[derive(Clone, Copy)]
struct Handlers {
    on_date: Callback<String>,
    on_time: Callback<String>,
    on_now: Callback<()>,
    date: Redraw,
    time: Redraw,
}

/// One handler each for the shell's life: fresh ones on every redraw, which a
/// keystroke in the source makes, would stay allocated until the Tool closes.
fn use_handlers(transform: Transform, pickers: Pickers) -> Handlers {
    let date = Redraw::new();
    let time = Redraw::new();
    // Whatever changes the source: a keystroke in it, or a pick in the other field.
    use_effect(move || {
        let source = transform.source();
        date.refresh(&source);
        time.refresh(&source);
    });
    Handlers {
        on_date: use_callback(move |value: String| pick_in(transform, pickers.date, &value, date)),
        on_time: use_callback(move |value: String| pick_in(transform, pickers.time, &value, time)),
        on_now: use_callback(move |()| press_in(transform, pickers.now, [date, time])),
        date,
        time,
    }
}

/// When a field is drawn anew, which a new key does: the page does not write a
/// value that has not changed, so a field that holds what the user left in it
/// would otherwise go on showing it.
#[derive(Clone, Copy)]
struct Redraw {
    /// How often it has been told to.
    drawn: Signal<u32>,
    /// The source as it was when the user cleared the field, which is left as
    /// it is to be finished. Once the source is another, the field no longer
    /// holds what the source shows, and is drawn anew ([`refresh`](Self::refresh)).
    cleared_at: Signal<Option<String>>,
}

impl Redraw {
    fn new() -> Self {
        Self {
            drawn: use_signal(|| 0),
            cleared_at: use_signal(|| None),
        }
    }

    /// A field left cleared is drawn anew once the source is another.
    fn refresh(mut self, source: &str) {
        let stale = self
            .cleared_at
            .peek()
            .as_deref()
            .is_some_and(|cleared_at| cleared_at != source);
        if stale {
            self.cleared_at.set(None);
            self.drawn += 1;
        }
    }

    fn now(mut self) {
        self.drawn += 1;
    }
}

/// One field, showing the source as it is now.
fn picker_field(
    picker: Picker,
    transform: Transform,
    on_input: Callback<String>,
    redraw: Redraw,
) -> Element {
    let Picker {
        label,
        name,
        field_type,
        show,
        ..
    } = picker;
    let source = transform.source();
    rsx! {
        TextField {
            key: "{redraw.drawn}",
            label,
            name,
            placeholder: String::new(),
            field_type,
            value: show(&source),
            on_input,
        }
    }
}

/// A press of the button. A source it gives is shown in both fields, drawn
/// anew: a field the user cleared, and then left, would otherwise stay blank
/// where the source shows what it showed before.
fn press_in(transform: Transform, button: SourceButton, fields: [Redraw; 2]) {
    if press(transform, button) {
        for field in fields {
            field.now();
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

/// A pick, and then the field as the user left it. Where the source does not
/// show what they left (a value that is no moment, a value the source makes
/// into another) the field is drawn anew, with the source's own text, as a field
/// `main` draws from its source is. A cleared field is left: the browser reports
/// an empty value while a segment of a date or a time is missing, and drawing
/// the field anew would take the user's focus before they can finish it. It is
/// drawn anew once the source is another (`Redraw::cleared_at`).
fn pick_in(transform: Transform, picker: Picker, value: &str, mut redraw: Redraw) {
    pick(transform, picker.write, value);
    let source = transform.source();
    if value.is_empty() {
        redraw.cleared_at.set(Some(source));
        return;
    }
    redraw.cleared_at.set(None);
    if (picker.show)(&source) != value {
        redraw.now();
    }
}

/// A pick: it writes over the source as it is now, not as it was when the field
/// was drawn. A cleared field writes nothing.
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
