//! The passes over attributes.

use super::{Source, is_dangerous_uri};

/// Cuts `on*` attributes between a `<` and the next `>`.
pub(super) fn strip_event_handlers(html: &str) -> String {
    let source = Source::new(html);
    let mut in_tag = false;
    source.rewrite(|at, _| match source.chars.get(at) {
        Some('<') if !in_tag => {
            in_tag = true;
            None
        }
        Some('>') => {
            in_tag = false;
            None
        }
        _ => (in_tag && starts_handler(&source, at)).then(|| handler_end(&source, at)),
    })
}

/// `on` and a letter, with at least one character of the three before the end.
fn starts_handler(source: &Source, at: usize) -> bool {
    at + 2 < source.chars.len()
        && source.reads(at, "on")
        && source
            .lowercase
            .get(at + 2)
            .is_some_and(char::is_ascii_alphabetic)
}

/// Past the attribute's name, its value if it has one, and the spaces after.
fn handler_end(source: &Source, at: usize) -> usize {
    let mut end = source.find(at, |c| matches!(c, '=' | ' ' | '>'));
    if source.chars.get(end) == Some(&'=') {
        let value = end + 1;
        end = match source.chars.get(value) {
            Some(&quote @ ('"' | '\'')) => source.after(value + 1, quote),
            _ => source.find(value, |c| matches!(c, ' ' | '>')),
        };
    }
    source.find(end, |c| c != ' ')
}

/// Puts `#` in place of a quoted `javascript:` or `data:` value of `href` or
/// `src`, in tags and in text alike.
pub(super) fn neuter_dangerous_uris(html: &str) -> String {
    let source = Source::new(html);
    source.rewrite(|at, out| {
        let attribute = ["href=", "src="].into_iter().find(|attribute| {
            at + attribute.len() < source.chars.len() && source.reads(at, attribute)
        })?;
        let value = at + attribute.len();
        out.extend(source.chars.get(at..value)?);
        // An unquoted value is not rewritten. The name has been written by
        // now, so it ends up in the output twice, as before the split.
        let &quote = source
            .chars
            .get(value)
            .filter(|&&c| matches!(c, '"' | '\''))?;
        let start = value + 1;
        let end = source.find(start, |c| c == quote);
        let uri: String = source.chars.get(start..end)?.iter().collect();
        out.push(quote);
        if is_dangerous_uri(uri.to_lowercase().trim_start()) {
            out.push('#');
        } else {
            out.push_str(&uri);
        }
        if end >= source.chars.len() {
            return Some(end);
        }
        out.push(quote);
        Some(end + 1)
    })
}
