//! The file added: what it is, the notice that a large one comes with, and the
//! URI, the tag and the CSS that hold it, each to copy.

use std::rc::Rc;

use dioxus::prelude::*;
use logic_data_uri::Encoded;
use logic_image_base64::format_file_size;
use ui::components::copy_button::CopyButton;
use ui::components::textarea_field::TextareaField;
use ui::components::tool_status::ToolStatus;

/// What `main` says of a file over 30 KB.
const LARGE_FILE_NOTICE: &str =
    "File exceeds 30 KB — consider using a regular file reference for better performance";

#[component]
pub(super) fn EncodeView(file: Rc<Encoded>) -> Element {
    let Encoded {
        css_url,
        data_uri,
        encoded_size,
        file_name,
        html_img_tag,
        is_image,
        is_large_file,
        mime_type,
        original_size,
    } = &*file;
    let sizes = format!(
        "Original: {} — Encoded: {}",
        format_file_size(*original_size),
        format_file_size(*encoded_size)
    );
    let notices = if *is_large_file {
        vec![LARGE_FILE_NOTICE.to_owned()]
    } else {
        Vec::new()
    };
    rsx! {
        div { class: "flex items-start gap-4",
            if *is_image {
                img {
                    class: "max-h-24 max-w-24 shrink-0 rounded-lg border border-gray-800 object-contain",
                    alt: "Preview of {mime_type} file",
                    src: "{data_uri}",
                }
            }
            div { class: "flex flex-col gap-1",
                p { class: "text-body-sm text-gray-300", "{file_name} — {mime_type}" }
                p { class: "text-body-xs text-gray-500", "{sizes}" }
            }
        }
        ToolStatus { error: None, notices }
        div { class: "border-t-2 border-dashed border-gray-900" }
        div { class: "flex flex-col gap-4", "aria-live": "polite",
            Output {
                label: "Data URI",
                copy: "data URI",
                name: "data-uri-output",
                rows: 4,
                value: data_uri.clone(),
            }
            if let Some(tag) = html_img_tag {
                Output {
                    label: "HTML <img> Tag",
                    copy: "HTML tag",
                    name: "html-img-tag",
                    rows: 3,
                    value: tag.clone(),
                }
            }
            if let Some(css) = css_url {
                Output {
                    label: "CSS url()",
                    copy: "CSS url()",
                    name: "css-url",
                    rows: 3,
                    value: css.clone(),
                }
            }
        }
    }
}

/// One output: a disabled box under its label, with Copy beside the label.
#[component]
fn Output(
    label: &'static str,
    copy: &'static str,
    name: &'static str,
    rows: u32,
    value: String,
) -> Element {
    rsx! {
        div { class: "flex min-h-0 flex-col gap-2",
            TextareaField {
                label: label.to_owned(),
                name,
                placeholder: String::new(),
                value: value.clone(),
                on_input: move |_| {},
                rows,
                disabled: true,
                label_extra: rsx! {
                    CopyButton { label: copy.to_owned(), value }
                },
            }
        }
    }
}
