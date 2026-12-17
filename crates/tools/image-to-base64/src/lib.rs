//! Image to Base64, `main`'s `src/components/feature/image/ImageToBase64.tsx`:
//! an image added, shown with its name, size and file size, and its Base64,
//! data URI and `<img>` tag to copy. It saves nothing, and never reads a file
//! but the one added.

use dioxus::prelude::*;
use logic_image_base64::{data_uri, encode, format_base64_size, format_file_size, html_tag};
use registry::ToolKey;
use ui::entry::{FileProcessor, ToolEntry, ToolView};
use ui::shells::file_processor::{FileProcessorProps, Source, TextBlock};

pub static ENTRY: ToolEntry<FileProcessor> = ui::tool_entry!(
    ImageToBase64,
    extern "image_to_base64" fn ImageToBase64Entry() -> ToolView<FileProcessor>
);

#[expect(non_snake_case, reason = "ADR-0035 §7 names the entry so")]
fn ImageToBase64Entry((): ()) -> ToolView<FileProcessor> {
    ToolView::file_processor_text(FileProcessorProps {
        title: ToolKey::ImageToBase64.tool().name.to_owned(),
        description: Some(ToolKey::ImageToBase64.tool().description.to_owned()),
        trigger_label: "Encode Image",
        upload_label: "Select image to encode",
        noun: "image",
        accept: "image/*",
        reject_label: "Please select an image file",
        placeholder: "Add an image to encode it as Base64",
        source: draw,
        process: blocks,
    })
}

/// The Data URI, the Base64 alone with its length, and the `<img>` tag, in the
/// order `main` lists them.
#[expect(
    clippy::unnecessary_wraps,
    reason = "the shell's `Process` can fail, as another Tool's can; nothing can make this one fail"
)]
fn blocks(source: &Source) -> Result<Vec<TextBlock>, String> {
    let base64 = encode(source.bytes());
    let uri = data_uri(source.mime_type(), &base64);
    let tag = html_tag(&uri, source.name(), source.width(), source.height());
    let size = format_base64_size(base64.len());
    Ok(vec![
        TextBlock::new("Data URI", uri),
        TextBlock::new("Base64", base64).with_details(size),
        TextBlock::new("HTML tag", tag),
    ])
}

/// The image, then its name, its own size and the file's.
fn draw(source: &Source) -> Element {
    let (name, width, height) = (source.name(), source.width(), source.height());
    let size = format_file_size(source.size());
    rsx! {
        div { class: "flex grow flex-col items-center justify-center gap-2 p-4",
            if let Some(url) = source.preview_url() {
                img {
                    class: "max-h-60 max-w-full rounded-lg border border-gray-800 object-contain",
                    alt: "{name}",
                    src: "{url}",
                }
            }
            p { class: "text-center text-body-xs text-gray-500",
                "{name} — {width}x{height} — {size}"
            }
        }
    }
}

#[cfg(test)]
mod tests;
