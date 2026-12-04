//! QR Code Generator, `main`'s
//! `src/components/feature/generator/QrCodeGenerator.tsx`: a QR code of the
//! text, redrawn as you type or change the size, the error-correction level or
//! a colour. Download saves the PNG and Copy takes the SVG, both in the
//! output's label. It saves nothing: a QR text can be a Wi-Fi password.
//!
//! The text is never read as markup. The image is a PNG data URL and an SVG
//! that [`logic_qrcode`] builds from the modules and from the two colours, which
//! it takes only as `#RRGGBB`.

use std::num::IntErrorKind;

use logic_qrcode::{qr_png_data_url, qr_svg_string};
use registry::ToolKey;
use ui::entry::{ToolEntry, ToolView, Transformer};
use ui::shells::codec::SelectChoice;
use ui::shells::transformer::{
    Adjust, ImageWithText, Picks, RowColor, RowRange, RowSelect, TextForm,
    TransformerAdjustShellProps, TransformerImage,
};

pub static ENTRY: ToolEntry<Transformer> = ui::tool_entry!(
    QrCodeGenerator,
    extern "qr_code_generator" fn QrCodeGeneratorEntry() -> ToolView<Transformer>
);

/// What `main`'s `errorLabel` says for any error: the text may not fit a QR code.
const ERROR: &str = "Unable to make a QR code from this text \u{2014} it may be too long";

/// The smallest and largest size, in pixels, that the slider holds.
const MIN_SIZE: u32 = 128;
const MAX_SIZE: u32 = 512;

/// The size, the error-correction level, then the two colours: `main`'s order
/// and labels. [`Picks`] reads them back in the same order.
const ADJUSTMENTS: &[Adjust] = &[
    Adjust::Range(RowRange {
        label: "Size",
        unit: "px",
        min: MIN_SIZE,
        max: MAX_SIZE,
        initial: 256,
    }),
    Adjust::Select(RowSelect {
        label: "Error Correction",
        options: LEVELS,
        initial: "M",
        only_while: None,
    }),
    Adjust::Color(RowColor {
        label: "Foreground",
        initial: "#000000",
    }),
    Adjust::Color(RowColor {
        label: "Background",
        initial: "#ffffff",
    }),
];

const LEVELS: &[SelectChoice] = &[
    SelectChoice {
        value: "L",
        label: "Low (L)",
    },
    SelectChoice {
        value: "M",
        label: "Medium (M)",
    },
    SelectChoice {
        value: "Q",
        label: "Quartile (Q)",
    },
    SelectChoice {
        value: "H",
        label: "High (H)",
    },
];

/// The text form of the image, which Copy takes.
struct Svg;

impl TextForm for Svg {
    const LABEL: &'static str = "SVG";
}

#[expect(non_snake_case, reason = "ADR-0035 §7 names the entry so")]
fn QrCodeGeneratorEntry((): ()) -> ToolView<Transformer> {
    ToolView::transformer_adjust::<ImageWithText<Svg>>(TransformerAdjustShellProps {
        title: ToolKey::QrCodeGenerator.tool().name.to_owned(),
        description: Some(ToolKey::QrCodeGenerator.tool().description.to_owned()),
        trigger_label: "Generate QR Code",
        source_label: "Text or URL".to_owned(),
        source_placeholder: "https://example.com".to_owned(),
        result_label: "QR Code",
        result_placeholder: "Type text or a URL on the left to make its QR code".to_owned(),
        adjustments: ADJUSTMENTS,
        compute: qr_code,
    })
}

/// The size the row holds, from the slider's range: its number box can hold any
/// text, and an image is drawn pixel by pixel, so it is held to the range
/// (`main` draws whatever size it is given).
fn size(held: &str) -> u32 {
    match held.parse::<u32>() {
        Ok(size) => size.clamp(MIN_SIZE, MAX_SIZE),
        Err(error) if *error.kind() == IntErrorKind::PosOverflow => MAX_SIZE,
        Err(_) => MIN_SIZE,
    }
}

/// The PNG data URL and the SVG of the text as typed, with its blanks, under
/// what the row holds.
fn images(source: &str, chosen: &str) -> Result<(String, String), String> {
    let picks = Picks::of(chosen);
    let (size, level) = (size(picks.value(0)), picks.value(1));
    let (foreground, background) = (picks.value(2), picks.value(3));
    let png = qr_png_data_url(source, size, foreground, background, level);
    let svg = qr_svg_string(source, size, foreground, background, level);
    png.ok().zip(svg.ok()).ok_or_else(|| ERROR.to_owned())
}

fn qr_code(source: &str, chosen: &str) -> Result<TransformerImage, String> {
    let (png, svg) = images(source, chosen)?;
    Ok(TransformerImage::new("QR Code", "qr-code.png", png).with_copy(svg))
}

#[cfg(test)]
mod tests;
