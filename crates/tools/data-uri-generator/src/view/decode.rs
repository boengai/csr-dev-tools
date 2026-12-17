//! A data URI pasted, and what it is: the image it shows, its type, its
//! encoding and size, and the button that downloads it as a file.

use std::rc::Rc;

use dioxus::prelude::*;
use logic_data_uri::Decoded;
use logic_image_base64::format_file_size;
use ui::components::button::{Button, ButtonVariant};
use ui::components::textarea_field::TextareaField;
use ui::components::tool_status::ToolStatus;

use crate::session::Decoding;

/// What `main` says of text that is not a data URI.
pub(super) const INVALID: &str = "Invalid data URI format (e.g., data:image/png;base64,...)";

/// What it says while there is nothing to show.
pub(super) const PROMPT: &str = "Paste a data URI to decode and preview";

/// The box, and beside it the result, side by side from tablet width.
#[component]
pub(super) fn DecodeView(
    input: String,
    decoding: Decoding,
    on_input: EventHandler<String>,
    on_download: EventHandler<()>,
) -> Element {
    let error = (decoding == Decoding::Invalid).then(|| INVALID.to_owned());
    rsx! {
        ToolStatus { error }
        div { class: "flex grow flex-col gap-6 tablet:flex-row",
            div { class: "flex min-h-0 min-w-0 flex-1 flex-col gap-2",
                TextareaField {
                    label: "Data URI",
                    name: "decode-input",
                    placeholder: "Paste data URI (e.g., data:image/png;base64,...)",
                    value: input,
                    on_input,
                    rows: 12,
                }
            }
            div { class: "border-t-2 border-dashed border-gray-900 tablet:border-t-0 tablet:border-l-2" }
            div {
                class: "flex min-h-0 min-w-0 flex-1 flex-col items-center gap-6",
                "aria-live": "polite",
                match decoding {
                    Decoding::Ready(decoded) => rsx! {
                        Result { decoded, on_download }
                    },
                    _ => rsx! {
                        p { class: "text-body-sm text-gray-500", "{PROMPT}" }
                    },
                }
            }
        }
    }
}

/// The button that downloads the file.
pub(super) const DOWNLOAD: &str = "Download";

/// The image if it is one, what the data is, and Download.
#[component]
fn Result(decoded: Rc<Decoded>, on_download: EventHandler<()>) -> Element {
    let Decoded {
        decoded_size,
        encoding,
        mime_type,
        preview_uri,
        ..
    } = &*decoded;
    let size = format_file_size(*decoded_size);
    rsx! {
        if let Some(uri) = preview_uri {
            img {
                class: "max-h-80 max-w-full rounded-lg object-contain",
                alt: "Preview of {mime_type} file",
                src: "{uri}",
            }
        }
        div { class: "flex flex-col gap-1 text-center",
            p { class: "text-body-sm text-gray-300", "MIME Type: {mime_type}" }
            p { class: "text-body-xs text-gray-500", "Encoding: {encoding} — Decoded size: {size}" }
        }
        Button {
            aria_label: "Download decoded file".to_owned(),
            block: true,
            variant: ButtonVariant::Primary,
            on_click: move |()| on_download.call(()),
            "{DOWNLOAD}"
        }
    }
}
