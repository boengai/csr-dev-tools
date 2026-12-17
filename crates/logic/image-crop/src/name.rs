//! What the download is called and what it is saved as.

/// The name the download is given, `main`'s `getDownloadFilename`: `cropped-`,
/// the source's name without its last extension (the regular expression
/// `/\.[^.]+$/`), a dot, and the last part of the source's name split on dots.
/// A name with no dot is its own last part, so `photo` gives
/// `cropped-photo.photo`, and a name that ends in a dot has none, so it gives
/// `png`: both as on `main`.
pub fn download_name(source_name: &str) -> String {
    let base = match source_name.rsplit_once('.') {
        Some((base, extension)) if !extension.is_empty() => base,
        _ => source_name,
    };
    let last = source_name.rsplit('.').next().unwrap_or_default();
    let extension = if last.is_empty() { "png" } else { last };
    format!("cropped-{base}.{extension}")
}

/// The type the cut-out is encoded as, `file.type || 'image/png'`: the source's
/// own, and PNG for a file with none. A browser that cannot encode the type
/// gives PNG, as `canvas.toBlob` does.
pub fn output_format(mime_type: &str) -> &str {
    if mime_type.is_empty() {
        "image/png"
    } else {
        mime_type
    }
}
