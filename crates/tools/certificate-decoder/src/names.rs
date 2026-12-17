//! `main`'s `formatDistinguishedName`.

use ui::text::trim_js;

/// A name as RFC 4514 writes it, each part trimmed and the parts joined with
/// a comma and a space. A comma inside a value is escaped (`\,`), and an
/// escaped character is kept with its backslash, so the comma stays in its
/// part. Empty parts are dropped.
pub(crate) fn format_name(name: &str) -> String {
    let mut parts: Vec<String> = Vec::new();
    let mut part = String::new();
    let mut chars = name.chars();
    while let Some(c) = chars.next() {
        match c {
            // The character after a backslash is part of the value.
            '\\' => {
                part.push(c);
                part.extend(chars.next());
            }
            ',' => parts.push(std::mem::take(&mut part)),
            _ => part.push(c),
        }
    }
    parts.push(part);
    let parts: Vec<&str> = parts
        .iter()
        .map(|part| trim_js(part))
        .filter(|part| !part.is_empty())
        .collect();
    parts.join(", ")
}
