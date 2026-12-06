//! The button that downloads the PDF a Tool compiled.

use dioxus::logger::tracing::warn;
use dioxus::prelude::*;

use super::bytes::PdfBytes;
use crate::components::button::{Button, ButtonVariant};
use crate::components::icons::DownloadIcon;
use crate::primitives::toast;

/// `csr-dev-tools_<slug>_<time>.pdf`, `main`'s name for the file, with the
/// time in milliseconds.
fn file_name(slug: &str, time: i64) -> String {
    format!("csr-dev-tools_{slug}_{time}.pdf")
}

/// Saves `bytes` as a PDF file, named for the Tool by `filename_slug`. It is
/// disabled while `bytes` hold nothing.
#[component]
pub fn DownloadPdfButton(bytes: PdfBytes, filename_slug: String) -> Element {
    let disabled = bytes.is_empty();
    rsx! {
        Button {
            variant: ButtonVariant::Primary,
            disabled,
            icon: rsx! {
                DownloadIcon {}
            },
            on_click: move |()| {
                let name = file_name(&filename_slug, platform::date::now().unwrap_or_default());
                if let Err(error) = platform::download::save_bytes(
                    bytes.as_slice(),
                    "application/pdf",
                    &name,
                ) {
                    warn!("{name} could not be saved: {error}");
                    toast::error(format!("Failed to download {name}"));
                }
            },
            "Download"
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_file_is_named_for_the_tool_and_the_time() {
        assert_eq!(
            file_name("combined", 1_765_000_000_123),
            "csr-dev-tools_combined_1765000000123.pdf"
        );
    }
}
