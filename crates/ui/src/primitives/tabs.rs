#![doc = include_str!("tabs.md")]

mod event;
mod keys;
mod list;
mod panel;
mod state;
#[cfg(test)]
mod tests;

use std::sync::atomic::{AtomicU32, Ordering};

use dioxus::prelude::*;

use self::list::{TabLabel, TabList};
use self::panel::Panel;

/// One tab: the label on its button, and what its panel holds while it is
/// selected.
#[derive(Clone, Debug, PartialEq)]
pub struct TabItem {
    /// What the owner stores to say which tab is selected.
    pub value: String,
    pub label: String,
    pub disabled: bool,
    pub content: Element,
}

impl TabItem {
    pub fn new(value: impl Into<String>, label: impl Into<String>, content: Element) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            disabled: false,
            content,
        }
    }

    /// A disabled tab cannot be selected, and the arrow keys skip it.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// What tells the tabs' ids apart, as React's `useId` does.
static INSTANCES: AtomicU32 = AtomicU32::new(0);

/// Tabs: a list of buttons that each select a panel. The owner holds the
/// selection with `value` and changes it in `on_change`, or leaves it to the
/// tabs, which start on `default_value` or the first tab.
///
/// ```no_run
/// # use dioxus::prelude::*;
/// # use ui::primitives::tabs::{TabItem, Tabs};
/// fn modes() -> Element {
///     let mut mode = use_signal(|| "cidr".to_owned());
///     rsx! {
///         Tabs {
///             items: vec![
///                 TabItem::new("cidr", "CIDR Notation", rsx! { "a CIDR field" }),
///                 TabItem::new("ip-mask", "IP + Mask", rsx! { "an IP and a mask" }),
///             ],
///             value: Some(mode()),
///             on_change: move |value| mode.set(value),
///         }
///     }
/// }
/// ```
///
/// Like every common component, it takes no class (ADR-0034 §5):
///
/// ```compile_fail
/// # use dioxus::prelude::*;
/// # use ui::primitives::tabs::Tabs;
/// fn modes() -> Element {
///     rsx! {
///         Tabs { items: vec![], class: "unstyled" }
///     }
/// }
/// ```
#[component]
pub fn Tabs(
    items: Vec<TabItem>,
    /// The selected tab's value, when the owner holds it. Without it the tabs
    /// keep their own.
    value: Option<String>,
    default_value: Option<String>,
    /// A tab other than the selected one was picked.
    on_change: Option<EventHandler<String>>,
    aria_label: Option<String>,
) -> Element {
    let instance = use_hook(|| INSTANCES.fetch_add(1, Ordering::Relaxed));
    let mut own =
        use_signal(|| default_value.or_else(|| items.first().map(|item| item.value.clone())));
    let controlled = value.is_some();
    let current = value.or_else(|| own.read().clone());
    let selected = current
        .as_deref()
        .and_then(|current| items.iter().position(|item| item.value == current));
    let ids = |kind: &str, index: usize| format!("tabs-{instance}-{kind}-{index}");

    let labels: Vec<TabLabel> = (items.iter().enumerate())
        .map(|(index, item)| TabLabel {
            value: item.value.clone(),
            id: ids("tab", index),
            controls: ids("panel", index),
            text: item.label.clone(),
            disabled: item.disabled,
        })
        .collect();
    let values: Vec<String> = items.iter().map(|item| item.value.clone()).collect();

    rsx! {
        div { class: "flex size-full grow flex-col",
            TabList {
                labels,
                selected,
                aria_label,
                on_pick: move |index: usize| {
                    let Some(picked) = keys::picked(&values, selected, index).map(str::to_owned)
                    else {
                        return;
                    };
                    // An owner that holds the value may refuse the pick, and the tabs must not
                    // remember it for when it lets go.
                    if !controlled {
                        own.set(Some(picked.clone()));
                    }
                    if let Some(report) = on_change {
                        report.call(picked);
                    }
                },
            }
            for (index, item) in items.into_iter().enumerate() {
                Panel {
                    key: "{item.value}",
                    id: ids("panel", index),
                    labelled_by: ids("tab", index),
                    active: selected == Some(index),
                    content: item.content,
                }
            }
        }
    }
}
