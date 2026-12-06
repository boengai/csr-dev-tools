#![doc = include_str!("radio.md")]

use std::sync::atomic::{AtomicU32, Ordering};

use dioxus::prelude::*;

/// What tells the groups' names apart. Native radios group by `name` across
/// the whole page, so two groups with one name would be one group.
static INSTANCES: AtomicU32 = AtomicU32::new(0);

/// One choice of a [`RadioGroup`]: the `value` the owner stores, and the
/// `label` the visitor reads beside its button.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RadioOption {
    pub value: String,
    pub label: String,
    pub disabled: bool,
}

impl RadioOption {
    pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            disabled: false,
        }
    }

    /// A disabled option cannot be picked, and the arrow keys skip it.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// A group of radio buttons, of which one is picked, as `main`'s
/// `RadioGroupInput` is. The owner holds `value` and takes every change in
/// `on_change`, which gets the picked option's `value`. A `value` that is no
/// option's leaves every button unpicked.
///
/// The group is named by an `aria_label`, or by the visible text whose id is
/// `aria_labelledby`: `<label for>` cannot name a `radiogroup`, which is what
/// `FieldForm` does with its label. It takes no class (ADR-0034 §5), and no
/// `name`, `disabled` or `on_blur`: the group makes its own unique `name`, and
/// no Tool passes the others.
///
/// ```no_run
/// # use dioxus::prelude::*;
/// # use ui::primitives::radio::{RadioGroup, RadioOption};
/// fn background() -> Element {
///     let mut choice = use_signal(|| "transparent".to_owned());
///     rsx! {
///         RadioGroup {
///             aria_label: "Background",
///             options: vec![
///                 RadioOption::new("transparent", "Transparent"),
///                 RadioOption::new("white", "White"),
///                 RadioOption::new("custom", "Custom"),
///             ],
///             value: choice(),
///             on_change: move |value| choice.set(value),
///         }
///     }
/// }
/// ```
///
/// ```compile_fail
/// # use dioxus::prelude::*;
/// # use ui::primitives::radio::RadioGroup;
/// fn background() -> Element {
///     rsx! {
///         RadioGroup {
///             options: vec![],
///             value: "",
///             on_change: move |_| {},
///             class: "unstyled",
///         }
///     }
/// }
/// ```
#[component]
pub fn RadioGroup(
    options: Vec<RadioOption>,
    value: String,
    on_change: EventHandler<String>,
    aria_label: Option<String>,
    aria_labelledby: Option<String>,
    id: Option<String>,
) -> Element {
    let group = use_hook(|| format!("radio-group-{}", INSTANCES.fetch_add(1, Ordering::Relaxed)));
    rsx! {
        div {
            class: "flex flex-wrap items-center gap-4",
            role: "radiogroup",
            "aria-label": aria_label,
            "aria-labelledby": aria_labelledby,
            id,
            for option in options {
                label {
                    class: "flex cursor-pointer items-center gap-1.5 text-body-sm text-gray-300",
                    key: "{option.value}",
                    span { class: "relative flex size-4 shrink-0",
                        input {
                            class: "peer size-4 shrink-0 cursor-pointer appearance-none rounded-full border border-gray-700 bg-gray-800 transition-colors checked:border-primary disabled:cursor-not-allowed disabled:opacity-50",
                            r#type: "radio",
                            checked: option.value == value,
                            disabled: option.disabled,
                            name: "{group}",
                            value: "{option.value}",
                            onchange: {
                                let picked = option.value.clone();
                                move |_| on_change.call(picked.clone())
                            },
                        }
                        span { class: "pointer-events-none invisible absolute inset-0 m-auto size-2 rounded-full bg-primary peer-checked:visible peer-disabled:opacity-50" }
                    }
                    "{option.label}"
                }
            }
        }
    }
}

#[cfg(test)]
mod tests;
