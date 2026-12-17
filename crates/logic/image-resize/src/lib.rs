//! Image Resizer's words and numbers, `main`'s `ImageResizer.tsx` and the size
//! arithmetic of `processImage` and `calculateDimensions` (`utils/image.ts`):
//! the three modes and what each says, the size boxes, the output format the
//! control keeps or sets, and the size of the canvas with the part of the image
//! drawn on it. The pixels are the browser's own and `logic-resample`'s
//! (`platform::image`), as on `main`.

mod layout;
mod number;

use logic_image_convert::{format_of, is_lossy};

pub use self::layout::{ASPECT_RATIO, Layout, TOO_LARGE, layout};
pub use self::number::{js_number, parse_dimension};

/// How the image is brought to the size, `main`'s `ImageResizeMode`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// Shrink to fit within the box, keeping the aspect ratio; a blank side is
    /// not limited and an image already smaller is not enlarged.
    Fit,
    /// Exactly width by height: scaled to cover the box, the overflow cropped
    /// from the centre.
    Cover,
    /// Exactly width by height: each axis scaled alone.
    Stretch,
}

/// The modes in the order of `main`'s `MODE_OPTIONS`.
pub const MODES: [Mode; 3] = [Mode::Fit, Mode::Cover, Mode::Stretch];

/// The mode the control starts at, `main`'s `INITIAL_SETTINGS`.
pub const INITIAL_MODE: Mode = Mode::Fit;

/// The quality the control starts at, as its option's value.
pub const INITIAL_QUALITY: &str = "0.9";

/// The value of the Format control's "Keep original format" option, which is
/// also the format the control starts at.
pub const ORIGINAL: &str = "original";

/// What `main`'s `ImageFormatSelectInput` calls that option.
pub const ORIGINAL_LABEL: &str = "Keep original format";

/// The type a file is written as when "keep original" cannot be, `main`'s
/// `resolveFormat`.
const FALLBACK: &str = "image/png";

impl Mode {
    /// The option's value, `main`'s `ImageResizeMode`.
    pub fn value(self) -> &'static str {
        match self {
            Self::Fit => "fit",
            Self::Cover => "cover",
            Self::Stretch => "stretch",
        }
    }

    /// The option's label, `main`'s `MODE_OPTIONS`.
    pub fn label(self) -> &'static str {
        match self {
            Self::Fit => "Fit within",
            Self::Cover => "Exact — crop to fill",
            Self::Stretch => "Exact — stretch",
        }
    }

    /// The mode of an option's value.
    pub fn from_value(value: &str) -> Option<Self> {
        MODES.into_iter().find(|mode| mode.value() == value)
    }

    /// The sentence said under the controls, `main`'s `MODE_HINT`.
    pub fn hint(self) -> &'static str {
        match self {
            Self::Cover => {
                "Every image becomes exactly width × height. It is scaled to cover the box and the overflow is cropped from the centre, so nothing is distorted."
            }
            Self::Fit => {
                "Each image shrinks to fit within the box and keeps its aspect ratio. Leave a side blank to limit only the other; images already smaller are not enlarged."
            }
            Self::Stretch => {
                "Every image becomes exactly width × height. Images with a different shape are stretched to fill, which distorts them."
            }
        }
    }

    /// Whether the size is exact, so that both sides are needed.
    pub fn is_exact(self) -> bool {
        self != Self::Fit
    }

    /// The width box's label.
    pub fn width_label(self) -> &'static str {
        if self.is_exact() {
            "Width"
        } else {
            "Max width"
        }
    }

    /// The height box's label.
    pub fn height_label(self) -> &'static str {
        if self.is_exact() {
            "Height"
        } else {
            "Max height"
        }
    }
}

/// Whether the sizes are complete enough to resize, `main`'s `ready`: a fit
/// needs one side, an exact size both.
pub fn is_ready(mode: Mode, width: Option<f64>, height: Option<f64>) -> bool {
    if mode.is_exact() {
        width.is_some() && height.is_some()
    } else {
        width.is_some() || height.is_some()
    }
}

/// Whether the Quality control is live, `main`'s `showQuality`: for "keep
/// original", which may be a lossy file, and for a lossy format.
pub fn shows_quality(choice: &str) -> bool {
    choice == ORIGINAL || is_lossy(choice)
}

/// The sentence under the controls about quality, if there is one.
pub fn quality_note(choice: &str) -> Option<String> {
    if choice == ORIGINAL {
        return Some(
            "Quality applies to JPEG, WebP, and AVIF images; other formats are lossless."
                .to_owned(),
        );
    }
    if shows_quality(choice) {
        return None;
    }
    let label = format_of(choice).map_or("", |format| format.label);
    Some(format!(
        "{label} is lossless, so it has no quality setting. Choose JPEG or WebP to set quality."
    ))
}

/// The type a file is written as, `main`'s `resolveFormat`: the format chosen,
/// or for "keep original" the file's own type when the browser writes it, and
/// PNG when it does not (GIF, BMP, an SVG). `writable` is what the browser
/// writes.
pub fn resolve_format(choice: &str, file_type: &str, writable: &[&str]) -> String {
    if choice != ORIGINAL {
        return choice.to_owned();
    }
    if format_of(file_type).is_some() && writable.contains(&file_type) {
        file_type.to_owned()
    } else {
        FALLBACK.to_owned()
    }
}

/// The quality the encoder is given for a file written as `format`, `main`'s
/// `LOSSY_FORMATS.has(target) ? Number(quality) : 1`.
pub fn quality_for(format: &str, quality: &str) -> f64 {
    if is_lossy(format) {
        logic_image_convert::quality_number(quality)
    } else {
        1.0
    }
}

/// Pillow's reducing gap for the resampling: `main`'s `REDUCING_GAP`, which
/// Pillow documents as indistinguishable from a full Lanczos pass.
pub const REDUCING_GAP: f64 = 3.0;

#[cfg(test)]
mod tests;
