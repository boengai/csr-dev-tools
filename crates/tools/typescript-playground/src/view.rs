//! What the Tool draws, in the order `main` lays it out: the two editors side
//! by side (stacked on a phone), then the status region with the diagnostics.

use dioxus::prelude::*;
use ui::components::copy_button::CopyButton;
use ui::components::tool_status::ToolStatus;

use crate::diagnostics::{Diagnostic, Level, summary};

/// The element the TypeScript editor is made in.
pub(crate) const TS_PARENT_ID: &str = "typescript-playground-ts";
/// The element the JavaScript editor is made in.
pub(crate) const JS_PARENT_ID: &str = "typescript-playground-js";

/// `main`'s `EditorSkeleton`, drawn over an editor until it is made.
#[component]
fn Skeleton() -> Element {
    rsx! {
        div { class: "absolute inset-0 flex animate-pulse items-center justify-center rounded bg-gray-800",
            span { class: "text-body-xs text-gray-500", "Loading editor..." }
        }
    }
}

/// An editor's frame. The editor is made by the bridge in the element with
/// `host`, which the page leaves alone.
#[component]
fn Frame(host: &'static str, loading: bool) -> Element {
    rsx! {
        div { class: "relative h-[300px] overflow-hidden rounded border border-gray-800 tablet:h-[400px]",
            div { id: host, class: "h-full w-full" }
            if loading {
                Skeleton {}
            }
        }
    }
}

/// The status region: `No errors`, or the counts and the list.
#[component]
fn Diagnostics(diagnostics: Vec<Diagnostic>) -> Element {
    rsx! {
        if diagnostics.is_empty() {
            p { class: "text-body-xs text-success", "No errors" }
        } else {
            p { class: "text-body-xs font-semibold text-gray-300", "{summary(&diagnostics)}" }
            ul { class: "max-h-40 overflow-y-auto rounded border border-gray-800 bg-gray-950 p-2",
                // By place: two markers may say the same at the same spot.
                for (place, diagnostic) in diagnostics.iter().enumerate() {
                    li {
                        key: "{place}",
                        class: "flex items-start gap-2 px-1 py-0.5 font-mono text-body-xs",
                        "aria-label": diagnostic.name(),
                        span { class: if diagnostic.level == Level::Error { "shrink-0 text-error" } else { "shrink-0 text-warning" },
                            if diagnostic.level == Level::Error {
                                "●"
                            } else {
                                "▲"
                            }
                        }
                        span { class: "shrink-0 text-gray-500",
                            "Line {diagnostic.line}:{diagnostic.column}"
                        }
                        span { class: "text-gray-300", "{diagnostic.message}" }
                    }
                }
            }
        }
    }
}

/// The whole Tool for a state. `loading` is the editors not made yet, and
/// `fault` is why they could not be, or why the last emit failed. Either takes
/// `No errors` away, since nothing was checked, never the diagnostics already
/// reported. `copy` is what the copy button holds, which is nothing while the
/// output is not the document's.
#[component]
pub(crate) fn Screen(
    diagnostics: Vec<Diagnostic>,
    copy: String,
    loading: bool,
    fault: Option<String>,
) -> Element {
    let unchecked = (loading || fault.is_some()) && diagnostics.is_empty();
    rsx! {
        div { class: "flex w-full grow flex-col gap-4",
            ToolStatus { error: fault }
            div { class: "flex flex-col gap-4 tablet:flex-row",
                div {
                    class: "flex min-w-0 flex-1 flex-col gap-1",
                    "aria-label": "TypeScript code editor",
                    h3 { class: "text-body-sm font-semibold text-gray-100", "TypeScript" }
                    Frame { host: TS_PARENT_ID, loading }
                }
                div {
                    class: "flex min-w-0 flex-1 flex-col gap-1",
                    "aria-label": "JavaScript output (read-only)",
                    div { class: "flex items-center justify-between",
                        h3 { class: "text-body-sm font-semibold text-gray-100", "JavaScript" }
                        CopyButton { label: "JS", value: copy }
                    }
                    Frame { host: JS_PARENT_ID, loading }
                }
            }
            div {
                class: "flex flex-col gap-2",
                "aria-live": "polite",
                role: "status",
                if !unchecked {
                    Diagnostics { diagnostics }
                }
            }
        }
    }
}
