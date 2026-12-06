//! Image Converter's words and numbers, `main`'s `ImageConvertor.tsx`: the
//! formats it offers and what each is called and saved as, the quality scale,
//! whether a file needs the browser's encoder at all, and the name a result is
//! given. The pixels are the browser's own (`platform::image`), as on `main`.

/// A format of the Format control, `main`'s `IMAGE_LABEL`, `FILE_EXTENSIONS`
/// and `LOSSY_FORMATS`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Format {
    pub mime_type: &'static str,
    pub label: &'static str,
    pub extension: &'static str,
    /// Whether the encoder takes a quality for it.
    pub lossy: bool,
}

/// The formats, in the order `main`'s control lists those the browser can
/// encode (`ENCODABLE_FORMAT_CANDIDATES`).
pub const FORMATS: [Format; 6] = [
    Format {
        mime_type: "image/png",
        label: "PNG",
        extension: "png",
        lossy: false,
    },
    Format {
        mime_type: "image/jpeg",
        label: "JPEG",
        extension: "jpg",
        lossy: true,
    },
    Format {
        mime_type: "image/webp",
        label: "WebP",
        extension: "webp",
        lossy: true,
    },
    Format {
        mime_type: "image/gif",
        label: "GIF",
        extension: "gif",
        lossy: false,
    },
    Format {
        mime_type: "image/bmp",
        label: "BMP",
        extension: "bmp",
        lossy: false,
    },
    Format {
        mime_type: "image/avif",
        label: "AVIF",
        extension: "avif",
        lossy: true,
    },
];

/// The format the control starts at, `main`'s `INITIAL_SETTINGS`.
pub const INITIAL_FORMAT: &str = "image/webp";

/// The quality the control starts at, as its option's value.
pub const INITIAL_QUALITY: &str = "0.8";

/// The format of a type, or none for a type the control does not offer.
pub fn format_of(mime_type: &str) -> Option<&'static Format> {
    FORMATS.iter().find(|format| format.mime_type == mime_type)
}

/// Whether the quality control is live for the type, `main`'s
/// `LOSSY_FORMATS.has`. A type not offered is not lossy.
pub fn is_lossy(mime_type: &str) -> bool {
    format_of(mime_type).is_some_and(|format| format.lossy)
}

/// The quality control's options as `(value, label)`, 5% to 100% in steps of
/// 5: `main`'s `(((i + 1) * 5) / 100).toString()` and `${(i + 1) * 5}% Qual.`.
pub fn quality_options() -> Vec<(String, String)> {
    (1..=20_u32)
        .map(|step| {
            let percent = step * 5;
            (
                format!("{}", f64::from(percent) / 100.0),
                format!("{percent}% Qual."),
            )
        })
        .collect()
}

/// The number the encoder is given for an option's value, `main`'s
/// `Number(settings.quality)`. A value that is not a number is NaN, which the
/// encoder leaves to the browser's default.
pub fn quality_number(value: &str) -> f64 {
    let value = value.trim();
    if value.is_empty() {
        0.0
    } else {
        value.parse().unwrap_or(f64::NAN)
    }
}

/// Whether a file of type `source` is drawn and encoded to reach `target`:
/// `main`'s `processImage` hands back the file as it is for a format that takes
/// no quality when the type is already that format.
pub fn needs_encoding(source: &str, target: &str) -> bool {
    is_lossy(target) || source != target
}

/// The name of a result, `main`'s `parseFileName(name, format)`:
/// `csr-dev-tools_`, the name without its last part and with each character
/// that is not a letter, a digit, a hyphen or an underscore made an underscore,
/// the time in milliseconds, and the format's extension.
///
/// The characters are counted as JavaScript counts them, in UTF-16 units, so
/// an emoji becomes two underscores. A name with no dot has no stem, so it
/// gives `csr-dev-tools__<time>.<extension>`.
pub fn output_name(source_name: &str, extension: &str, now: i64) -> String {
    let parts: Vec<&str> = source_name.split('.').collect();
    let stem = parts
        .split_last()
        .map_or_default(|(_, stem)| stem.join("_"));
    let cleaned: String = stem.chars().flat_map(clean).collect();
    format!("csr-dev-tools_{cleaned}_{now}.{extension}")
}

/// A character as `/[^a-zA-Z0-9-_]/g` replaces it: kept, or one underscore for
/// each UTF-16 unit.
fn clean(letter: char) -> impl Iterator<Item = char> {
    let kept = letter.is_ascii_alphanumeric() || letter == '-' || letter == '_';
    let count = if kept { 1 } else { letter.len_utf16() };
    std::iter::repeat_n(if kept { letter } else { '_' }, count)
}

#[cfg(test)]
mod tests;
