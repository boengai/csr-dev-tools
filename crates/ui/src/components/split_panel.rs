//! [`SplitPanel`], `main`'s `SplitPanel.tsx` with its two `Pane`s: input and
//! output side by side from tablet width, stacked below it.

use dioxus::prelude::*;

#[component]
pub(crate) fn SplitPanel(input: Element, output: Element) -> Element {
    rsx! {
        div { class: "flex size-full grow flex-col gap-6 tablet:flex-row",
            div { class: "flex min-h-0 min-w-0 flex-1 flex-col gap-2", {input} }
            div { class: "border-t-2 border-dashed border-gray-900 tablet:border-t-0 tablet:border-l-2" }
            // The output is announced as it changes.
            div {
                class: "flex min-h-0 min-w-0 flex-1 flex-col gap-2",
                "aria-live": "polite",
                {output}
            }
        }
    }
}
