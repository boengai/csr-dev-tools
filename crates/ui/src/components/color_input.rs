//! [`ColorInput`], `main`'s `ColorInput.tsx`: the browser's own colour picker,
//! a swatch that opens it, with no visible label.

use dioxus::prelude::*;

/// How big the picker draws: `main`'s `size` variant.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ColorInputSize {
    /// A small swatch beside other controls: 32 by 48 pixels.
    #[default]
    Swatch,
    /// A bar as wide as its container: 40 pixels tall.
    Full,
}

impl ColorInputSize {
    fn class(self) -> &'static str {
        match self {
            Self::Swatch => {
                "h-8 w-12 shrink-0 cursor-pointer rounded border border-gray-700 bg-transparent p-1 [&::-webkit-color-swatch]:rounded [&::-webkit-color-swatch]:border-none [&::-webkit-color-swatch-wrapper]:p-0 disabled:cursor-not-allowed disabled:opacity-40"
            }
            Self::Full => {
                "h-10 w-full shrink-0 cursor-pointer rounded border border-gray-700 bg-transparent p-1 [&::-webkit-color-swatch]:rounded [&::-webkit-color-swatch]:border-none [&::-webkit-color-swatch-wrapper]:p-0 disabled:cursor-not-allowed disabled:opacity-40"
            }
        }
    }
}

/// A colour picker. It has no label to name it, so `aria_label` does. A caption
/// drawn beside it names it too, when it is a `<label for>` of its `id`: pressing
/// the caption then opens the picker, as on `main`. `value`
/// must be `#rrggbb`, the only form `<input type="color">` takes: anything else
/// makes the browser warn and show black. `on_input` gets `#rrggbb`, lowercase,
/// each time the visitor changes the colour. A `disabled` one is dimmed and does
/// not open, as on `main`.
///
/// ```no_run
/// # use dioxus::prelude::*;
/// # use ui::components::color_input::{ColorInput, ColorInputSize};
/// fn picker() -> Element {
///     let mut color = use_signal(|| "#3b82f6".to_owned());
///     rsx! {
///         ColorInput {
///             aria_label: "Color picker",
///             size: ColorInputSize::Full,
///             value: color(),
///             on_input: move |hex| color.set(hex),
///         }
///     }
/// }
/// ```
#[component]
pub fn ColorInput(
    aria_label: String,
    value: String,
    on_input: EventHandler<String>,
    #[props(default)] size: ColorInputSize,
    /// The input's `id`, which a `<label for>` names it by.
    id: Option<String>,
    #[props(default)] disabled: bool,
) -> Element {
    rsx! {
        input {
            class: size.class(),
            r#type: "color",
            id,
            disabled,
            "aria-label": aria_label,
            value,
            oninput: move |event| on_input.call(event.value()),
        }
    }
}

#[cfg(test)]
mod tests;
