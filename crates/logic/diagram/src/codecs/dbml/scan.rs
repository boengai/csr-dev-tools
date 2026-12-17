//! The regular expressions of `dbml.ts`, each as a matcher that reads what it
//! reads.

use crate::codecs::text::{is_js_space, skip_spaces, skip_spaces1, strip_word, word};

/// `^Table\s+(\w+)\s*\{?\s*$` on a trimmed line: the table's name.
pub(super) fn table_header(line: &str) -> Option<&str> {
    let (name, rest) = word(skip_spaces1(strip_word(line, "Table")?)?)?;
    let rest = skip_spaces(rest);
    let rest = skip_spaces(rest.strip_prefix('{').unwrap_or(rest));
    rest.is_empty().then_some(name)
}

/// `^Ref\s*:` on a trimmed line: what follows the colon.
pub(super) fn after_ref_keyword(line: &str) -> Option<&str> {
    skip_spaces(strip_word(line, "Ref")?).strip_prefix(':')
}

/// What a `Ref:` line says: the two columns and the symbol between them.
pub(super) struct RefLine<'a> {
    pub(super) left: (&'a str, &'a str),
    pub(super) right: (&'a str, &'a str),
    pub(super) symbol: &'a str,
}

/// `(\w+)\.(\w+)`.
fn column_ref(text: &str) -> Option<((&str, &str), &str)> {
    let (table, rest) = word(text)?;
    let (column, rest) = word(rest.strip_prefix('.')?)?;
    Some(((table, column), rest))
}

/// `\s*(\w+)\.(\w+)\s*(<>|[<>-])\s*(\w+)\.(\w+)\s*$`, after `Ref\s*:`.
pub(super) fn ref_line(after_colon: &str) -> Option<RefLine<'_>> {
    let (left, rest) = column_ref(skip_spaces(after_colon))?;
    let rest = skip_spaces(rest);
    let symbol = if rest.starts_with("<>") {
        "<>"
    } else {
        rest.get(..1).filter(|s| matches!(*s, "<" | ">" | "-"))?
    };
    let (right, rest) = column_ref(skip_spaces(rest.get(symbol.len()..)?))?;
    skip_spaces(rest).is_empty().then_some(RefLine {
        left,
        right,
        symbol,
    })
}

/// `^(.+?)\s*\[([^\]]*)\]\s*$` on a trimmed line: the text before the brackets
/// and what is inside them.
///
/// The text ends in the `]` that closes. The `[` is the first one after the
/// `]` before that (a `[` there is the only kind with no `]` inside), and not
/// the first character, since the text before it is not empty. The text before
/// it stops where the white space in front of the `[` starts, and has no line
/// break in it, since `.` does not match one.
pub(super) fn brackets(line: &str) -> Option<(&str, &str)> {
    let before_close = line.strip_suffix(']')?;
    let region = before_close.rsplit(']').next()?;
    let region_start = before_close.len() - region.len();
    let open = region
        .match_indices('[')
        .map(|(at, _)| region_start + at)
        .find(|&at| at > 0)?;
    let main = before_close.get(..open)?.trim_end_matches(is_js_space);
    let broken = |c: char| matches!(c, '\n' | '\r' | '\u{2028}' | '\u{2029}');
    if main.contains(broken) {
        return None;
    }
    Some((main, before_close.get(open + 1..)?))
}

/// `^([<>-]+)\s*(\w+)\.(\w+)$` on a trimmed `ref:` text: the table and column.
pub(super) fn inline_ref(text: &str) -> Option<(&str, &str)> {
    let rest = text.trim_start_matches(['<', '>', '-']);
    if rest.len() == text.len() {
        return None;
    }
    let ((table, column), rest) = column_ref(skip_spaces(rest))?;
    rest.is_empty().then_some((table, column))
}
