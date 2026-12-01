#![doc = include_str!("slider.md")]

use std::sync::atomic::{AtomicU32, Ordering};

use dioxus::prelude::*;

/// What tells the sliders' ids apart, as React's `useId` does.
static NEXT_ID: AtomicU32 = AtomicU32::new(0);

/// The value a slider shows: `value` read as a number, held between `min` and
/// `max`. Text that is not a number is `min`, as in `main`'s `RangeInput`.
fn held(value: &str, min: f64, max: f64) -> f64 {
    value
        .trim()
        .parse::<f64>()
        .ok()
        .filter(|number| number.is_finite())
        .map_or(min, |number| number.max(min).min(max))
}

/// What the number box passes on for what was typed in it, or `None` when it
/// passes nothing. The two partial texts of a number, an empty box and a lone
/// minus, pass as they are, so the owner can show them. Anything else must be
/// a number, and its fraction is dropped, as on `main`.
fn typed(raw: &str) -> Option<String> {
    if raw.is_empty() || raw == "-" {
        return Some(raw.to_owned());
    }
    let number = raw
        .parse::<f64>()
        .ok()
        .filter(|number| number.is_finite())?;
    // `+ 0.0` turns a negative zero into a zero, which JavaScript prints bare.
    Some(format!("{}", number.floor() + 0.0))
}

/// The step the browser uses for `step`: one that is not above zero is the
/// default, 1.
fn usable(step: f64) -> f64 {
    if step > 0.0 && step.is_finite() {
        step
    } else {
        1.0
    }
}

/// Where the range puts its thumb for `value`: the step nearest to it, counted
/// from `min` and no higher than the last one below `max`, as the browser
/// does. A value between two steps is what an owner may hold, so the fill is
/// drawn at the thumb, not at the value.
///
/// The steps are counted with a little slack, since `(3.0 - 0.1) / 0.1` is
/// 28.999999999999996 in binary and the browser's decimal arithmetic makes it
/// 29. The result keeps its binary noise: the browser reads it as the same
/// number.
fn snapped(value: f64, min: f64, max: f64, step: f64) -> f64 {
    const SLACK: f64 = 1e-9;
    let last = ((max - min) / step + SLACK).floor();
    let steps = ((value - min) / step + SLACK).round().min(last);
    min + steps * step
}

/// How far along the track `value` is, in percent: 0 when the range is empty.
fn fill_percent(value: f64, min: f64, max: f64) -> f64 {
    if max > min {
        (value - min) / (max - min) * 100.0
    } else {
        0.0
    }
}

/// A labelled slider: a range input and a number box side by side, under the
/// label, that show one value. The owner holds it as text, as `main`'s
/// `RangeInput` does, and decides what text it keeps.
///
/// The label names the number box, which is the one `for` points at, and the
/// range by `aria-labelledby`. Both are named by the same text.
///
/// ```no_run
/// # use dioxus::prelude::*;
/// # use ui::primitives::slider::Slider;
/// fn length() -> Element {
///     let mut length = use_signal(|| "16".to_owned());
///     rsx! {
///         Slider {
///             label: "Length",
///             min: 8.0,
///             max: 128.0,
///             value: length(),
///             on_change: move |text: String| length.set(text),
///         }
///     }
/// }
/// ```
///
/// Like every common component, it takes no class (ADR-0034 §5).
#[component]
pub fn Slider(
    label: String,
    min: f64,
    max: f64,
    /// How far one arrow key moves the range, and the numbers it can hold.
    #[props(default = 1.0)]
    step: f64,
    value: String,
    /// Called with the text the owner should now hold: the range's value,
    /// what was typed in the number box, or the value held within `min` and
    /// `max` when the box loses focus.
    on_change: EventHandler<String>,
) -> Element {
    let id = use_hook(|| format!("slider-{}", NEXT_ID.fetch_add(1, Ordering::Relaxed)));
    // What the number box was last typed with, and how often its value was written again.
    let mut typed_in = use_signal(|| None::<String>);
    let mut redrawn = use_signal(|| 0_u32);
    let owned = value.clone();
    let within = held(&value, min, max);
    let step = usable(step);
    let thumb = snapped(within, min, max, step);
    let percent = fill_percent(thumb, min, max);
    rsx! {
        fieldset { class: "flex w-full flex-col gap-1",
            label {
                class: "flex min-h-8 shrink-0 items-center pl-2 text-gray-100",
                r#for: "{id}",
                id: "{id}-label",
                "{label}"
            }
            div { class: "flex items-center gap-3",
                div { class: "relative flex h-4 flex-1 items-center",
                    div { class: "pointer-events-none absolute inset-x-0 h-1.5 rounded-full bg-gray-800",
                        div {
                            class: "h-full rounded-full bg-primary",
                            width: "{percent}%",
                        }
                    }
                    input {
                        class: "relative m-0 h-4 w-full cursor-pointer appearance-none bg-transparent focus-visible:outline-none [&::-moz-range-thumb]:size-4 [&::-moz-range-thumb]:rounded-full [&::-moz-range-thumb]:border [&::-moz-range-thumb]:border-gray-700 [&::-moz-range-thumb]:bg-gray-200 [&::-moz-range-thumb]:transition-colors [&::-moz-range-track]:bg-transparent [&::-webkit-slider-runnable-track]:bg-transparent [&::-webkit-slider-thumb]:size-4 [&::-webkit-slider-thumb]:appearance-none [&::-webkit-slider-thumb]:rounded-full [&::-webkit-slider-thumb]:border [&::-webkit-slider-thumb]:border-gray-700 [&::-webkit-slider-thumb]:bg-gray-200 [&::-webkit-slider-thumb]:transition-colors hover:[&::-moz-range-thumb]:bg-white hover:[&::-webkit-slider-thumb]:bg-white focus-visible:[&::-moz-range-thumb]:ring-2 focus-visible:[&::-moz-range-thumb]:ring-primary/30 focus-visible:[&::-webkit-slider-thumb]:ring-2 focus-visible:[&::-webkit-slider-thumb]:ring-primary/30",
                        r#type: "range",
                        "aria-labelledby": "{id}-label",
                        min: "{min}",
                        max: "{max}",
                        step: "{step}",
                        value: "{thumb}",
                        oninput: move |event| on_change.call(event.value()),
                    }
                }
                // Its value is written again when it loses focus showing text the owner
                // does not hold: a value the owner leaves as it was is otherwise never
                // written, and the browser would go on showing what was typed. A new key
                // makes the page write the element's attributes again.
                input {
                    key: "{redrawn}",
                    class: "text-sm w-16 rounded border border-gray-700 bg-gray-950 px-2 py-1 text-center font-mono text-gray-300",
                    id: "{id}",
                    r#type: "number",
                    min: "{min}",
                    max: "{max}",
                    value,
                    oninput: move |event| {
                        typed_in.set(Some(event.value()));
                        if let Some(text) = typed(&event.value()) {
                            on_change.call(text);
                        }
                    },
                    onblur: move |_| {
                        if typed_in.take().is_some_and(|text| text != owned) {
                            redrawn += 1;
                        }
                        on_change.call(format!("{within}"));
                    },
                }
            }
        }
    }
}

#[cfg(test)]
mod tests;
