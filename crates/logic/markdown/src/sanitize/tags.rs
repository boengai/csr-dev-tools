//! The passes that cut out elements by name.

use super::Source;

/// Cuts `<tag ...>...</tag ...>`, whatever its case. Without a closing tag,
/// only the opening one is cut.
pub(super) fn strip_with_content(html: &str, tag: &str) -> String {
    let source = Source::new(html);
    let open = format!("<{tag}");
    let close: Vec<char> = format!("</{tag}").chars().collect();
    source.rewrite(|at, _| {
        if !source.reads(at, &open) {
            return None;
        }
        let name_end = at + open.len();
        let whole_name = name_end >= source.chars.len()
            || matches!(
                source.lowercase.get(name_end),
                Some(' ' | '>' | '/' | '\t' | '\n')
            );
        if !whole_name {
            return None;
        }
        // The closing tag is searched for in the whole lowercase copy, which
        // may be longer than the text.
        let closing = source
            .lowercase
            .get(name_end..)
            .and_then(|tail| tail.windows(close.len()).position(|window| window == close));
        let from = closing.map_or(name_end, |found| name_end + found + close.len());
        Some(source.after(from, '>'))
    })
}

/// Cuts opening and self-closing tags: `<tag ...>`, `<tag/...>`.
pub(super) fn strip_opening(html: &str, tag: &str) -> String {
    let source = Source::new(html);
    let open = format!("<{tag}");
    source.rewrite(|at, _| {
        let name_end = at + open.len();
        let found = source.reads(at, &open)
            && name_end < source.chars.len()
            && matches!(source.lowercase.get(name_end), Some('/' | ' ' | '>'));
        found.then(|| source.after(name_end, '>'))
    })
}

/// Cuts everything from `</tag` to the next `>`, longer names included.
pub(super) fn strip_closing(html: &str, tag: &str) -> String {
    let source = Source::new(html);
    let close = format!("</{tag}");
    source.rewrite(|at, _| {
        source
            .reads(at, &close)
            .then(|| source.after(at + close.len(), '>'))
    })
}
