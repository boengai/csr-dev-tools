//! `main`'s `PdfSvgPreview`: the pages Typst drew, one under the other.

use std::rc::Rc;

use bridges::SanitizedMarkup;
use dioxus::prelude::*;

use crate::components::shadow_markup::use_shadow_markup;

/// The stylesheet of a page's shadow root, `main`'s `[&>svg]:h-auto
/// [&>svg]:w-full` and Tailwind's base rule that makes an SVG a block.
const RULES: &str = r"
:host { display: block }
svg { display: block; vertical-align: middle; width: 100%; height: auto }
";

#[component]
pub(super) fn PdfSvgPreview(pages: Rc<[Rc<SanitizedMarkup>]>) -> Element {
    if pages.is_empty() {
        return rsx! {
            div {
                class: "grid min-h-[300px] grow place-items-center rounded-lg border-2 border-gray-900 bg-gray-950 p-4 text-body-xs text-gray-500",
                "aria-label": "Empty preview",
                "Start typing to see a preview."
            }
        };
    }
    rsx! {
        div { class: "grow space-y-3 overflow-auto rounded-lg border-2 border-gray-900 bg-white p-4",
            // By place: a page is the nth one, and keeps its root while the next
            // compile gives it new markup.
            for (place, markup) in pages.iter().enumerate() {
                Page {
                    key: "{place}",
                    number: place + 1,
                    markup: Rc::clone(markup),
                }
            }
        }
    }
}

/// One page, in a shadow root of its own: its glyphs' ids are the page's.
///
/// The browser lays out and paints only the pages near the scroll position
/// (`content-visibility: auto`), which is most of the time a long document takes
/// to show (#923: 2.7 s of a 64-page preview). A page it has not laid out has the
/// shape of the page Typst draws, `us-letter` (`logic-pdf`'s preamble): 612 by
/// 792 points, so the scrollbar is the document's.
#[component]
fn Page(number: usize, markup: Rc<SanitizedMarkup>) -> Element {
    let shadow = use_shadow_markup(&markup, RULES);
    rsx! {
        if let Some(error) = shadow.problem() {
            p { class: "text-body-xs text-error", role: "alert",
                "The preview could not be drawn: {error}"
            }
        }
        div {
            class: "mx-auto w-full max-w-full [aspect-ratio:612/792] [content-visibility:auto]",
            "aria-label": "Page {number}",
            onmounted: move |event| shadow.mount(&event),
        }
    }
}
