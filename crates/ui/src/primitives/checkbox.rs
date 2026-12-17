//! [`Checkbox`], `main`'s `CheckboxInput` on the browser's own
//! `<input type="checkbox">` (ADR-0034 §2). `checkbox.md` is its behaviour
//! list.

use dioxus::prelude::*;

/// A box that is checked or not. The owner holds the state: `checked` is what
/// the box shows, and `on_change` gets the state the visitor's click or Space
/// asks for. The owner is to take every change: Dioxus writes `checked` only
/// when it changes, so a refused change leaves the box as the visitor set it.
/// No Tool refuses one.
///
/// It is named by an `aria_label`, or by the text of a `label` around it, as
/// `main`'s is. It takes no class (ADR-0034 §5), and no `disabled`, `name` or
/// `on_blur`: no Tool passes one, and `name` reaches no element on `main`
/// outside a form.
///
/// ```no_run
/// # use dioxus::prelude::*;
/// # use ui::primitives::checkbox::Checkbox;
/// fn sort_keys() -> Element {
///     let mut sort = use_signal(|| false);
///     rsx! {
///         label { class: "flex items-center gap-2",
///             Checkbox {
///                 checked: sort(),
///                 id: "yaml-sort-keys",
///                 on_change: move |on| sort.set(on),
///             }
///             "Sort Keys"
///         }
///     }
/// }
/// ```
///
/// ```compile_fail
/// # use dioxus::prelude::*;
/// # use ui::primitives::checkbox::Checkbox;
/// fn sort_keys() -> Element {
///     rsx! {
///         Checkbox { checked: true, on_change: move |_| {}, class: "unstyled" }
///     }
/// }
/// ```
#[component]
pub fn Checkbox(
    checked: bool,
    aria_label: Option<String>,
    id: Option<String>,
    on_change: EventHandler<bool>,
) -> Element {
    rsx! {
        span { class: "relative flex size-4 shrink-0",
            input {
                class: "peer size-4 shrink-0 cursor-pointer appearance-none rounded-sm border border-gray-700 bg-gray-800 transition-colors checked:border-primary checked:bg-primary",
                r#type: "checkbox",
                "aria-label": aria_label,
                checked,
                id,
                onchange: move |event| on_change.call(event.checked()),
            }
            svg {
                class: "pointer-events-none invisible absolute inset-0 m-auto text-white peer-checked:visible",
                fill: "none",
                height: "10",
                view_box: "0 0 12 10",
                width: "10",
                xmlns: "http://www.w3.org/2000/svg",
                path {
                    d: "M1 5L4.5 8.5L11 1.5",
                    stroke: "currentColor",
                    stroke_linecap: "round",
                    stroke_linejoin: "round",
                    stroke_width: "2",
                }
            }
        }
    }
}

#[cfg(test)]
pub(crate) mod tests;
