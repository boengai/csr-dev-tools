//! The `image` output: what the shell keeps of an image, what a data URL gives
//! Download, what is drawn, and the whole shell around a Tool that makes one.

use super::*;
use crate::shells::transformer::TextForm;

const PNG: &str = "data:image/png;base64,AAAA";

/// A Tool's text form, as it names one.
struct Svg;

impl TextForm for Svg {
    const LABEL: &'static str = "SVG";
}

fn image(copy: Option<&str>) -> TransformerImage {
    let image = TransformerImage::new("QR Code", "qr-code.png", PNG);
    match copy {
        Some(copy) => image.with_copy(copy),
        None => image,
    }
}

fn with_src(src: &str) -> TransformerImage {
    TransformerImage::new("QR Code", "qr-code.png", src)
}

mod drawing;
mod drawn;
mod rows;
mod saving;
mod shell;
