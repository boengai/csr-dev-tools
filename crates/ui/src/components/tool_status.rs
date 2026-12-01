//! [`ToolStatus`], `main`'s `ToolStatus.tsx`: the Tool status slot.

use dioxus::prelude::*;

/// The one fixed spot, owned by the shell, that says why there is no output.
/// It stays in the page while empty, so where it sits is part of the layout
/// (the contract suite finds it there); `empty:hidden` takes its gap away.
#[component]
pub(crate) fn ToolStatus(error: Option<String>) -> Element {
    rsx! {
        div {
            class: "flex flex-col gap-1 empty:hidden",
            "data-slot": "tool-status",
            if let Some(error) = error {
                // `pre-line`: a message keeps its line breaks.
                p {
                    class: "text-body-xs whitespace-pre-line text-error",
                    role: "alert",
                    "{error}"
                }
            }
        }
    }
}
