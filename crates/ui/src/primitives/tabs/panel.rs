//! A tab's panel.

use dioxus::prelude::*;

/// The panel of one tab. Its element stays while the tab is not selected, so
/// the tab's `aria-controls` has something to name; it is hidden and holds
/// nothing, so a Tool's tab content starts afresh when it comes back.
#[component]
pub(super) fn Panel(id: String, labelled_by: String, active: bool, content: Element) -> Element {
    rsx! {
        div {
            id,
            role: "tabpanel",
            tabindex: "0",
            "aria-labelledby": labelled_by,
            hidden: !active,
            class: "flex size-full grow flex-col overflow-y-auto focus-visible:ring-2 focus-visible:ring-primary focus-visible:ring-inset transition-[opacity,translate] duration-300 ease-in-out starting:translate-y-2.5 starting:opacity-0",
            if active {
                {content}
            }
        }
    }
}
