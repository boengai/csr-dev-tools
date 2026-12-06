#![doc = include_str!("select.md")]

mod effects;
mod keys;
mod list;
mod state;
#[cfg(test)]
mod tests;
mod trigger;

use std::sync::atomic::{AtomicU32, Ordering};

use dioxus::prelude::*;

use self::effects::use_effects;
use self::list::Layer;
use self::state::use_state;
use self::trigger::Trigger;
use super::list_keys::Candidate;

/// One choice: what the caller stores, what the user reads, and whether it
/// can be picked.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SelectOption {
    pub value: String,
    pub label: String,
    pub disabled: bool,
}

impl SelectOption {
    pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            disabled: false,
        }
    }
}

impl Candidate for SelectOption {
    fn label(&self) -> &str {
        &self.label
    }

    fn disabled(&self) -> bool {
        self.disabled
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SelectSize {
    #[default]
    Default,
    /// Tighter, for a control beside others in a toolbar.
    Compact,
}

impl SelectSize {
    fn class(self) -> &'static str {
        match self {
            Self::Default => "px-4 py-2",
            Self::Compact => "px-2 py-1 text-body-xs",
        }
    }

    fn chevron(self) -> u32 {
        match self {
            Self::Default => 20,
            Self::Compact => 16,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SelectWidth {
    /// As wide as the room it is given.
    #[default]
    Fill,
    /// As wide as its text.
    Fit,
}

impl SelectWidth {
    fn class(self) -> &'static str {
        match self {
            Self::Fill => "w-full grow",
            Self::Fit => "",
        }
    }
}

/// What tells the selects' ids apart, as React's `useId` does.
static INSTANCES: AtomicU32 = AtomicU32::new(0);

/// A select: a button that shows the picked option, and the list of options
/// it opens. It is always controlled: the owner holds `value` and changes it
/// in `on_change`. `None` and `""` show the placeholder.
///
/// A visible label names it through `id` (`<label for>`), and the list names
/// itself by that label's id, `{id}-label`, as `FieldForm` gives it; otherwise
/// give it an `aria_label`.
///
/// ```no_run
/// # use dioxus::prelude::*;
/// # use ui::primitives::select::{Select, SelectOption};
/// fn format() -> Element {
///     let mut format = use_signal(|| "html".to_owned());
///     rsx! {
///         Select {
///             aria_label: "Escape format",
///             options: vec![SelectOption::new("html", "HTML"), SelectOption::new("json", "JSON")],
///             value: Some(format()),
///             on_change: move |value| format.set(value),
///         }
///     }
/// }
/// ```
///
/// Like every common component, it takes no class (ADR-0034 §5):
///
/// ```compile_fail
/// # use dioxus::prelude::*;
/// # use ui::primitives::select::Select;
/// fn format() -> Element {
///     rsx! {
///         Select { options: vec![], on_change: move |_| {}, class: "unstyled" }
///     }
/// }
/// ```
#[component]
pub fn Select(
    options: ReadSignal<Vec<SelectOption>>,
    value: ReadSignal<Option<String>>,
    on_change: EventHandler<String>,
    placeholder: Option<String>,
    /// The trigger's `id`, which a `<label for>` names it by.
    id: Option<String>,
    aria_label: Option<String>,
    /// The id of the element that names the select, for a label that is not
    /// a `<label for>`.
    labelled_by: Option<String>,
    #[props(default)] size: SelectSize,
    #[props(default)] width: SelectWidth,
    #[props(default)] disabled: bool,
    /// Focus left the trigger. It does so when the list opens, as on `main`.
    on_blur: Option<EventHandler<()>>,
) -> Element {
    let instance = use_hook(|| INSTANCES.fetch_add(1, Ordering::Relaxed));
    let trigger_id = id.unwrap_or_else(|| format!("select-{instance}"));
    let list_id = format!("{trigger_id}-listbox");

    let state = use_state(options, value, on_change);
    use_context_provider(|| state);
    use_effects(&state, disabled);

    // The list takes the name the trigger has. A `<label for>` names the
    // trigger only, so the list points at the label by `FieldForm`'s id.
    let list_labelled_by = match (&aria_label, &labelled_by) {
        (Some(_), _) => None,
        (None, Some(labelled_by)) => Some(labelled_by.clone()),
        (None, None) => Some(format!("{trigger_id}-label")),
    };

    rsx! {
        Trigger {
            id: trigger_id,
            list_id: list_id.clone(),
            aria_label: aria_label.clone(),
            labelled_by,
            placeholder,
            size,
            width,
            disabled,
            on_blur,
        }
        if (state.open)() {
            Layer { list_id, aria_label, labelled_by: list_labelled_by }
        }
    }
}
