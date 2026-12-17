//! [`ToolStatus`], `main`'s `ToolStatus.tsx`: the Tool status slot.

use dioxus::prelude::*;

/// The one fixed spot that says why there is no output: a shell owns it, and a
/// `custom` Tool places it itself, since opting out of a shell does not opt out
/// of the error rule (ADR-0027). It stays in the page while empty, so where it
/// sits is part of the layout (the contract suite finds it there);
/// `empty:hidden` takes its gap away.
///
/// `notices` say the output is valid, but: each is a status for assistive
/// technology, and none shows beside an error, which says there is no output.
/// `children` go under the error, as what is offered for it (`main`'s
/// `errorAction`), and are not drawn without one.
///
/// ```no_run
/// # use dioxus::prelude::*;
/// # use ui::components::tool_status::ToolStatus;
/// fn status(octal: String) -> Element {
///     let error = (octal.len() != 3).then(|| "Enter a 3-digit octal number".to_owned());
///     rsx! {
///         ToolStatus { error }
///     }
/// }
/// ```
#[component]
pub fn ToolStatus(
    error: Option<String>,
    #[props(default)] notices: Vec<String>,
    children: Element,
) -> Element {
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
                {children}
            } else {
                // By place: two notices may say the same, and a key must be one's own.
                for (place, notice) in notices.into_iter().enumerate() {
                    p {
                        key: "{place}",
                        class: "text-body-xs text-warning",
                        role: "status",
                        "{notice}"
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests;
