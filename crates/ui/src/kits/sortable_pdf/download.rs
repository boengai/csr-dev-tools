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

/// What a click on the button does: it saves, unless `bytes` are out of date.
fn on_click(out_of_date: bool, save: impl FnOnce()) {
    if !out_of_date {
        save();
    }
}

/// Saves `bytes` as a PDF file, named for the Tool by `filename_slug`. It is
/// disabled while `bytes` hold nothing.
///
/// `out_of_date` says `bytes` are not of what the Tool shows now. The button
/// stays, and is unavailable: it says so (`aria-disabled`) and saves nothing,
/// but it is not `disabled`, which would take keyboard focus off it.
#[component]
pub fn DownloadPdfButton(
    bytes: PdfBytes,
    filename_slug: String,
    #[props(default)] out_of_date: bool,
) -> Element {
    let disabled = bytes.is_empty();
    rsx! {
        Button {
            variant: ButtonVariant::Primary,
            disabled,
            unavailable: out_of_date,
            icon: rsx! {
                DownloadIcon {}
            },
            on_click: move |()| {
                on_click(
                    out_of_date,
                    || {
                        let name = file_name(
                            &filename_slug,
                            platform::date::now().unwrap_or_default(),
                        );
                        if let Err(error) = platform::download::save_bytes(
                            bytes.as_slice(),
                            "application/pdf",
                            &name,
                        ) {
                            warn!("{name} could not be saved: {error}");
                            toast::error(format!("Failed to download {name}"));
                        }
                    },
                );
            },
            "Download"
        }
    }
}

#[cfg(test)]
mod tests {
    use dioxus::core::AttributeValue;

    use super::*;
    use crate::test_support::{attributes, text};

    fn download(bytes: Vec<u8>, out_of_date: bool) -> Element {
        rsx! {
            DownloadPdfButton {
                bytes: PdfBytes::new(bytes),
                filename_slug: "combined",
                out_of_date,
            }
        }
    }

    #[test]
    fn a_click_saves_unless_the_bytes_are_out_of_date() {
        let mut saved = 0;
        on_click(false, || saved += 1);
        assert_eq!(saved, 1);
        on_click(true, || saved += 1);
        assert_eq!(saved, 1, "an out of date click saves nothing");
    }

    #[test]
    fn out_of_date_bytes_leave_the_button_on_screen_unavailable_and_focusable() {
        fn app() -> Element {
            download(vec![1], true)
        }
        let set = attributes(app);
        assert_eq!(set.get("aria-disabled"), Some(&text("true")));
        assert_eq!(set.get("disabled"), Some(&AttributeValue::Bool(false)));
    }

    #[test]
    fn current_bytes_are_available() {
        fn app() -> Element {
            download(vec![1], false)
        }
        let set = attributes(app);
        assert!(matches!(
            set.get("aria-disabled"),
            None | Some(AttributeValue::None)
        ));
        assert_eq!(set.get("disabled"), Some(&AttributeValue::Bool(false)));
    }

    #[test]
    fn no_bytes_are_disabled() {
        fn app() -> Element {
            download(vec![], false)
        }
        assert_eq!(
            attributes(app).get("disabled"),
            Some(&AttributeValue::Bool(true))
        );
    }

    #[test]
    fn the_file_is_named_for_the_tool_and_the_time() {
        assert_eq!(
            file_name("combined", 1_765_000_000_123),
            "csr-dev-tools_combined_1765000000123.pdf"
        );
    }
}
