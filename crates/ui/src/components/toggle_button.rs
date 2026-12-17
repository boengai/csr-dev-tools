//! [`ToggleButton`], `main`'s `src/components/common/button/ToggleButton.tsx`
//! in its two sizes and its default and subtle variants.

use dioxus::prelude::*;

/// How a [`ToggleButton`] looks, `main`'s `variant`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ToggleVariant {
    /// Small monospace type, bold while pressed: a choice of a value.
    #[default]
    Default,
    /// Body type, a little less tall: an option switched on or off.
    Subtle,
}

impl ToggleVariant {
    fn class(self) -> &'static str {
        match self {
            Self::Default => "font-mono text-xs leading-7 data-[state=active]:font-bold",
            Self::Subtle => "py-1 text-body-xs",
        }
    }
}

/// How wide a [`ToggleButton`] is, `main`'s `size`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ToggleSize {
    /// Room around a word.
    #[default]
    Default,
    /// Narrow, and no narrower than a square: a single letter, such as a flag
    /// beside a field's label.
    Compact,
}

impl ToggleSize {
    fn class(self) -> &'static str {
        match self {
            Self::Default => "px-3",
            Self::Compact => "min-w-8 px-2",
        }
    }
}

/// What every size and variant shares.
const BASE: &str = "rounded border transition-colors data-[state=active]:border-primary data-[state=active]:bg-primary/20 data-[state=active]:text-primary data-[state=inactive]:border-gray-700 data-[state=inactive]:bg-transparent data-[state=inactive]:text-gray-500";

/// A `type="button"` that is pressed or not, one of a row of choices. A
/// pressed one is outlined and tinted in the primary colour.
///
/// It takes no class (ADR-0034 §5): a look that differs is a `size` or a
/// `variant`.
///
/// ```no_run
/// # use dioxus::prelude::*;
/// # use ui::components::toggle_button::ToggleButton;
/// fn algorithm() -> Element {
///     rsx! {
///         ToggleButton { pressed: true, on_click: move |()| {}, "SHA-256" }
///     }
/// }
/// ```
///
/// ```compile_fail
/// # use dioxus::prelude::*;
/// # use ui::components::toggle_button::ToggleButton;
/// fn algorithm() -> Element {
///     rsx! {
///         ToggleButton { pressed: true, on_click: move |()| {}, class: "unstyled" }
///     }
/// }
/// ```
#[component]
pub fn ToggleButton(
    pressed: bool,
    aria_label: Option<String>,
    #[props(default)] variant: ToggleVariant,
    #[props(default)] size: ToggleSize,
    on_click: EventHandler<()>,
    children: Element,
) -> Element {
    rsx! {
        button {
            class: format!("{BASE} {} {}", size.class(), variant.class()),
            r#type: "button",
            "aria-label": aria_label,
            "aria-pressed": "{pressed}",
            "data-state": if pressed { "active" } else { "inactive" },
            onclick: move |_| on_click.call(()),
            {children}
        }
    }
}

#[cfg(test)]
mod tests;
