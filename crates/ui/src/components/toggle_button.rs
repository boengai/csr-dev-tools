//! [`ToggleButton`], `main`'s `src/components/common/button/ToggleButton.tsx`
//! in its default size and variant.

use dioxus::prelude::*;

/// A `type="button"` that is pressed or not, one of a row of choices. A
/// pressed one is outlined and tinted in the primary colour.
///
/// It takes no class (ADR-0034 §5). `main`'s `size` and `variant` come with
/// the first Tool that needs a look other than the default.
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
    on_click: EventHandler<()>,
    children: Element,
) -> Element {
    rsx! {
        button {
            class: "rounded border px-3 font-mono text-xs leading-7 transition-colors data-[state=active]:border-primary data-[state=active]:bg-primary/20 data-[state=active]:font-bold data-[state=active]:text-primary data-[state=inactive]:border-gray-700 data-[state=inactive]:bg-transparent data-[state=inactive]:text-gray-500",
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
