//! [`ToggleButton`], `main`'s `src/components/common/button/ToggleButton.tsx`
//! in its default size, and in its default and subtle variants.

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

/// What every variant shares.
const BASE: &str = "rounded border px-3 transition-colors data-[state=active]:border-primary data-[state=active]:bg-primary/20 data-[state=active]:text-primary data-[state=inactive]:border-gray-700 data-[state=inactive]:bg-transparent data-[state=inactive]:text-gray-500";

/// A `type="button"` that is pressed or not, one of a row of choices. A
/// pressed one is outlined and tinted in the primary colour.
///
/// It takes no class (ADR-0034 §5). `main`'s `size` comes with the first Tool
/// that needs a look other than the default.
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
    on_click: EventHandler<()>,
    children: Element,
) -> Element {
    rsx! {
        button {
            class: format!("{BASE} {}", variant.class()),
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
