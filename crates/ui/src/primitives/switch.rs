//! [`Switch`], `main`'s `SwitchInput` on the browser's own
//! `<input type="checkbox" role="switch">` (ADR-0034 §2). `switch.md` is its
//! behaviour list.

use dioxus::prelude::*;

/// A setting that is on or off. The owner holds the state: `checked` is what
/// the switch shows, and `on_change` gets the state the visitor's click, Space
/// or Enter asks for. The owner is to take every change: Dioxus writes
/// `checked` only when it changes, so a refused change leaves the switch as
/// the visitor set it.
///
/// It is named by the text of the `label` whose `for` is its `id`, as `main`'s
/// is. It takes no class (ADR-0034 §5), and no `disabled`, `aria_label`,
/// `name` or `on_blur`: nothing passes one.
///
/// ```no_run
/// # use dioxus::prelude::*;
/// # use ui::primitives::switch::Switch;
/// fn animation() -> Element {
///     let mut on = use_signal(|| false);
///     rsx! {
///         label { r#for: "bg-animation", "Background animation" }
///         Switch { checked: on(), id: "bg-animation", on_change: move |next| on.set(next) }
///     }
/// }
/// ```
///
/// ```compile_fail
/// # use dioxus::prelude::*;
/// # use ui::primitives::switch::Switch;
/// fn animation() -> Element {
///     rsx! {
///         Switch { checked: true, id: "bg-animation", on_change: move |_| {}, class: "unstyled" }
///     }
/// }
/// ```
#[component]
pub fn Switch(checked: bool, id: String, on_change: EventHandler<bool>) -> Element {
    rsx! {
        span { class: "relative flex h-6 w-11 shrink-0",
            input {
                class: "peer size-full cursor-pointer appearance-none rounded-full border border-gray-700 bg-gray-800 transition-colors checked:border-primary checked:bg-primary",
                r#type: "checkbox",
                role: "switch",
                checked,
                id,
                onchange: move |event| on_change.call(event.checked()),
                // The browser toggles a checkbox on Space only; `main`'s is a
                // button, which Enter presses too.
                onkeydown: move |event| {
                    if event.key() == Key::Enter {
                        on_change.call(!checked);
                    }
                },
            }
            span { class: "pointer-events-none absolute top-0.5 left-px size-5 translate-x-0.5 rounded-full bg-white transition-transform peer-checked:translate-x-5" }
        }
    }
}

#[cfg(test)]
mod tests;
