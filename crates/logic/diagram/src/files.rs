//! The files a diagram is written to and read from (`index.tsx` of
//! `main`'s Tool).

use crate::document::DiagramDocument;

/// `JSON.stringify(documentToSchema(doc), null, 2)`.
#[must_use]
pub fn export_json(document: &DiagramDocument) -> String {
    // A schema is maps, lists, text and finite numbers: all of them JSON.
    serde_json::to_string_pretty(&document.to_schema()).unwrap_or_default()
}

/// A diagram's name as a file name's stem: everything but ASCII letters,
/// digits, `-` and `_` becomes `_`, one for each UTF-16 unit as `main`'s
/// regular expression has it, and the rest in lower case.
#[must_use]
pub fn file_stem(name: &str) -> String {
    name.chars()
        .flat_map(|c| {
            let kept = c.is_ascii_alphanumeric() || c == '-' || c == '_';
            let (c, times) = if kept {
                (c.to_ascii_lowercase(), 1)
            } else {
                ('_', c.len_utf16())
            };
            std::iter::repeat_n(c, times)
        })
        .collect()
}

/// The name of the diagram in an imported file: the file's, without `.json`.
#[must_use]
pub fn imported_name(file_name: &str) -> &str {
    let cut = file_name.len().saturating_sub(".json".len());
    match (file_name.get(..cut), file_name.get(cut..)) {
        (Some(stem), Some(end)) if end.eq_ignore_ascii_case(".json") => stem,
        _ => file_name,
    }
}
