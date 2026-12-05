//! Base64 to Image, `main`'s `src/components/feature/image/Base64ToImage.tsx`: a
//! Base64 string or a `data:image/...` URI, shown as the image it is as you type,
//! with a Download. The caption ("16×16 PNG image, about 1.2 KB") is the image's
//! alt text and the notice in the status slot. It saves nothing.
//!
//! The text is never read as markup: the image is the data URI as an `<img>`
//! loads it, which runs no script even for an SVG. The size comes from the
//! image's header ([`logic_base64_image`]), and any failure is `main`'s one
//! message.

use logic_base64_image::{INVALID, base64_to_image_info};
use registry::ToolKey;
use ui::entry::{ToolEntry, ToolView, Transformer};
use ui::shells::transformer::{TransformerImage, TransformerImageShellProps};

pub static ENTRY: ToolEntry<Transformer> = ui::tool_entry!(
    Base64ToImage,
    extern "base64_to_image" fn Base64ToImageEntry() -> ToolView<Transformer>
);

#[expect(non_snake_case, reason = "ADR-0035 §7 names the entry so")]
fn Base64ToImageEntry((): ()) -> ToolView<Transformer> {
    ToolView::transformer_textarea_captioned(TransformerImageShellProps {
        title: ToolKey::Base64ToImage.tool().name.to_owned(),
        description: Some(ToolKey::Base64ToImage.tool().description.to_owned()),
        trigger_label: "Convert Base64 to Image",
        source_label: "Base64 or Data URI".to_owned(),
        source_placeholder: "Paste base64 string or data:image/... URI".to_owned(),
        result_label: "Image".to_owned(),
        result_placeholder: "Paste Base64 data or a data:image URI on the left to see the image"
            .to_owned(),
        compute: image,
    })
}

/// The image of the text, or `main`'s `errorLabel`.
fn image(source: &str) -> Result<TransformerImage, String> {
    let info = base64_to_image_info(source).ok_or_else(|| INVALID.to_owned())?;
    Ok(TransformerImage::new(
        info.caption(),
        info.filename(),
        keep_whitespace(&info.data_uri),
    ))
}

/// The data URI with the tabs and line breaks of its data written as escapes.
/// The size and the preview are of the bytes the URI's data holds, with them;
/// Download reads the URL as the URL standard does, which drops them, so an SVG
/// broken across lines would be saved with its tokens run together. The head
/// (before the first comma) is left as it is.
fn keep_whitespace(data_uri: &str) -> String {
    let Some((head, data)) = data_uri.split_once(',') else {
        return data_uri.to_owned();
    };
    let mut kept = String::with_capacity(data_uri.len());
    kept.push_str(head);
    kept.push(',');
    for char in data.chars() {
        match char {
            '\t' => kept.push_str("%09"),
            '\n' => kept.push_str("%0A"),
            '\r' => kept.push_str("%0D"),
            _ => kept.push(char),
        }
    }
    kept
}

#[cfg(test)]
mod tests;
