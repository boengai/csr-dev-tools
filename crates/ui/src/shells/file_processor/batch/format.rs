//! How the batch says sizes and counts, as `main`'s `formatFileSize`,
//! `formatDimensions`, `joinDetails` and `countLabel` do.

use super::Noun;

const KB: u64 = 1024;
const MB: u64 = 1024 * 1024;

/// `formatFileSize`: bytes under 1 KB as they are, then KB, then MB, each with
/// one decimal.
pub(super) fn file_size(bytes: u64) -> String {
    if bytes < KB {
        return format!("{bytes} B");
    }
    let (unit, name) = if bytes < MB { (KB, "KB") } else { (MB, "MB") };
    // Tenths, rounded half up as `toFixed(1)` does of a size a binary fraction
    // holds exactly.
    let tenths = (u128::from(bytes) * 10 + u128::from(unit) / 2) / u128::from(unit);
    format!("{}.{} {name}", tenths / 10, tenths % 10)
}

/// `1920 × 1080`, or nothing while either side is not known.
pub(super) fn dimensions(width: u32, height: u32) -> Option<String> {
    (width > 0 && height > 0).then(|| format!("{width} × {height}"))
}

/// The parts that there are, joined by a dot.
pub(super) fn details<const N: usize>(parts: [Option<String>; N]) -> String {
    parts.into_iter().flatten().collect::<Vec<_>>().join(" · ")
}

/// `1 image`, `3 images`.
pub(super) fn count(count: usize, noun: Noun) -> String {
    format!("{count} {}", if count == 1 { noun.one } else { noun.other })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_read_as_main_reads_them() {
        assert_eq!(file_size(0), "0 B");
        assert_eq!(file_size(1023), "1023 B");
        assert_eq!(file_size(1024), "1.0 KB");
        assert_eq!(file_size(1536), "1.5 KB");
        assert_eq!(file_size(1024 * 1024 - 1), "1024.0 KB");
        assert_eq!(file_size(1024 * 1024), "1.0 MB");
        assert_eq!(file_size(5 * 1024 * 1024 + 512 * 1024), "5.5 MB");
        assert_eq!(file_size(u64::MAX), "17592186044416.0 MB");
    }

    #[test]
    fn a_size_not_known_is_not_said() {
        assert_eq!(dimensions(800, 600), Some("800 × 600".to_owned()));
        assert_eq!(dimensions(0, 600), None);
        assert_eq!(dimensions(800, 0), None);
    }

    #[test]
    fn details_skip_what_is_missing() {
        assert_eq!(
            details([Some("a.png".to_owned()), None, Some("2 KB".to_owned())]),
            "a.png · 2 KB"
        );
        assert_eq!(details([None, None]), "");
    }

    #[test]
    fn a_count_names_one_or_many() {
        let noun = Noun {
            one: "image",
            other: "images",
        };
        assert_eq!(count(1, noun), "1 image");
        assert_eq!(count(0, noun), "0 images");
        assert_eq!(count(3, noun), "3 images");
    }
}
