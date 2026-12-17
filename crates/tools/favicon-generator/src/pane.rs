//! What the Tool draws in the input pane: the image, with its name and size
//! (`FaviconGenerator.tsx`'s `renderSource`).

use dioxus::prelude::*;
use ui::shells::file_processor::Source;

pub(crate) fn draw_source(source: &Source) -> Element {
    let (name, width, height) = (source.name(), source.width(), source.height());
    rsx! {
        div { class: "flex grow flex-col items-center justify-center gap-2 p-4",
            if let Some(url) = source.preview_url() {
                img {
                    class: "max-h-60 max-w-full rounded border border-gray-800",
                    alt: "source",
                    src: "{url}",
                }
            }
            p { class: "text-center text-body-xs text-gray-500", "{name} — {width}x{height}" }
        }
    }
}
