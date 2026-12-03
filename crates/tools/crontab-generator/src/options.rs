//! The options: an editor for each of the five fields (`FieldEditor` in
//! `CrontabGenerator.tsx`), each a row of mode buttons and what the mode
//! takes. Every change is the immediate setter: `main`'s text and number
//! boxes call `setOptions`, with no pause for typing.

use dioxus::prelude::*;
use logic_crontab::{Config, Field, Mode};
use ui::components::toggle_button::{ToggleButton, ToggleVariant};
use ui::shells::generator::Edit;

use crate::fields::{FIELDS, Meta, field_mut, field_ref};

/// The mode buttons, in the order `main` lists them.
const MODES: [(Mode, &str); 4] = [
    (Mode::Every, "Every"),
    (Mode::Specific, "Specific"),
    (Mode::Range, "Range"),
    (Mode::Interval, "Interval"),
];

/// What a box looks like: `main`'s `TextInput` in its default size.
const BOX: &str = "flex w-full grow cursor-pointer items-center justify-between gap-2 rounded-sm border border-gray-700 bg-gray-950 px-4 py-2 text-gray-200 transition-colors focus-within:border-primary focus-within:shadow-[0_0_0_2px_oklch(0.55_0.22_310/0.15)]";

/// The five editors, the minute first.
pub(crate) fn draw(config: &Config, set: Callback<Edit<Config>>) -> Element {
    rsx! {
        div { class: "flex flex-col gap-4",
            for index in 0..FIELDS.len() {
                FieldEditor {
                    key: "{index}",
                    index,
                    field: field_ref(config, index).clone(),
                    set,
                }
            }
        }
    }
}

/// One field's label, its mode buttons, and below them what its mode takes.
#[component]
fn FieldEditor(index: usize, field: Field, set: Callback<Edit<Config>>) -> Element {
    let meta = &FIELDS[index];
    let (min, max) = (meta.min, meta.max);
    rsx! {
        div { class: "flex flex-col gap-2",
            div { class: "flex items-center gap-3",
                span { class: "w-32 shrink-0 text-body-xs font-medium text-gray-300",
                    "{meta.label} ({min}–{max})"
                }
                div { class: "flex flex-wrap gap-1",
                    for (mode, name) in MODES {
                        ToggleButton {
                            key: "{name}",
                            pressed: field.mode == mode,
                            on_click: move |()| {
                                set.call(
                                    Box::new(move |config: &mut Config| {
                                        *field_mut(config, index) = Field::with_mode(mode, min, max, index == 0);
                                    }),
                                );
                            },
                            "{name}"
                        }
                    }
                }
            }
            match field.mode {
                Mode::Specific => rsx! {
                    Specific { index, field, set }
                },
                Mode::Range => rsx! {
                    Range { index, field, set }
                },
                Mode::Interval => rsx! {
                    Interval { index, field, set }
                },
                Mode::Every => rsx! {},
            }
        }
    }
}

/// The values: a button for each month or day of the week, and a box of
/// comma-separated numbers for the rest.
#[component]
fn Specific(index: usize, field: Field, set: Callback<Edit<Config>>) -> Element {
    let meta = &FIELDS[index];
    let Some(names) = meta.names else {
        let (min, max) = (meta.min, meta.max);
        let placeholder = format!("e.g. {min},{}", (min + 15.0).min(max));
        return rsx! {
            div { class: "ml-32 w-48",
                Input {
                    label: format!("{} specific values", meta.label),
                    name: format!("field-{index}-specific"),
                    placeholder,
                    value: field.values_text(),
                    on_input: move |text: String| {
                        set.call(
                            Box::new(move |config: &mut Config| {
                                field_mut(config, index).type_values(&text, min, max);
                            }),
                        );
                    },
                }
            }
        };
    };
    rsx! {
        div { class: "ml-32 flex flex-wrap gap-1",
            for (place, name) in names.iter().enumerate() {
                ToggleButton {
                    key: "{name}",
                    variant: ToggleVariant::Subtle,
                    pressed: field.has(meta.value_of(place)),
                    on_click: move |()| {
                        let value = FIELDS[index].value_of(place);
                        set.call(
                            Box::new(move |config: &mut Config| field_mut(config, index).toggle(value)),
                        );
                    },
                    "{name}"
                }
            }
        }
    }
}

/// The start and the end of a range.
#[component]
fn Range(index: usize, field: Field, set: Callback<Edit<Config>>) -> Element {
    let Meta {
        label, min, max, ..
    } = FIELDS[index];
    rsx! {
        div { class: "ml-32 flex items-center gap-2",
            span { class: "text-body-xs text-gray-500", "Start:" }
            div { class: "w-16",
                Input {
                    label: format!("{label} range start"),
                    name: format!("field-{index}-range-start"),
                    number: Some((min, max)),
                    value: field.range_start_text(min),
                    on_input: move |text: String| {
                        set.call(
                            Box::new(move |config: &mut Config| {
                                field_mut(config, index).type_range_start(&text, min);
                            }),
                        );
                    },
                }
            }
            span { class: "text-body-xs text-gray-500", "End:" }
            div { class: "w-16",
                Input {
                    label: format!("{label} range end"),
                    name: format!("field-{index}-range-end"),
                    number: Some((min, max)),
                    value: field.range_end_text(max),
                    on_input: move |text: String| {
                        set.call(
                            Box::new(move |config: &mut Config| {
                                field_mut(config, index).type_range_end(&text, max);
                            }),
                        );
                    },
                }
            }
        }
    }
}

/// How often: every so many minutes, hours or days.
#[component]
fn Interval(index: usize, field: Field, set: Callback<Edit<Config>>) -> Element {
    let label = FIELDS[index].label;
    rsx! {
        div { class: "ml-32 flex items-center gap-2",
            span { class: "text-body-xs text-gray-500", "Every" }
            div { class: "w-16",
                Input {
                    label: format!("{label} interval"),
                    name: format!("field-{index}-interval"),
                    number: Some((1.0, f64::INFINITY)),
                    value: field.interval_text(),
                    on_input: move |text: String| {
                        set.call(
                            Box::new(move |config: &mut Config| {
                                field_mut(config, index).type_interval(&text);
                            }),
                        );
                    },
                }
            }
        }
    }
}

/// A one-line box with no label drawn, `main`'s `TextInput` and its
/// label-less `FieldForm`: a text box, or a number box with the least and the
/// greatest it takes (the browser's own limits on its spinner). `main`'s box
/// is controlled, so what is typed gives way to the value it makes (`5e1` is
/// `5`, `0,x` is `0`) as soon as it is typed. Here the page keeps the text
/// while the value it makes is the one it already shows, so the box is drawn
/// again, from the value, when the box loses focus: not on `change`, which a
/// number box's arrow keys fire at once, and the box would lose focus with them.
#[component]
fn Input(
    label: String,
    name: String,
    #[props(default)] placeholder: String,
    number: Option<(f64, f64)>,
    value: String,
    on_input: EventHandler<String>,
) -> Element {
    let (kind, min, max) = match number {
        Some((min, max)) => (
            "number",
            Some(min.to_string()),
            max.is_finite().then(|| max.to_string()),
        ),
        None => ("text", None, None),
    };
    let mut committed = use_signal(|| 0_u32);
    rsx! {
        div { class: BOX,
            // A list of one: Dioxus replaces an element when its key changes only
            // among siblings.
            for settled in [committed()] {
                input {
                    key: "{settled}",
                    onblur: move |_| committed += 1,
                    class: "w-full grow",
                    aria_label: label.clone(),
                    autocomplete: "off",
                    autocorrect: "off",
                    max: max.clone(),
                    min: min.clone(),
                    name: name.clone(),
                    oninput: move |event| on_input.call(event.value()),
                    placeholder: placeholder.clone(),
                    spellcheck: "false",
                    r#type: kind,
                    value: value.clone(),
                }
            }
        }
    }
}
