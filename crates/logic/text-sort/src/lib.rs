//! Text Sort & Dedupe's lines, `main`'s `src/utils/text-sort.ts`. Lengths are
//! UTF-16 code units, as JavaScript's `String.length` counts them, whitespace
//! is what `String.prototype.trim` removes, and a number is read as
//! `parseFloat` reads it.
//!
//! The A → Z and Z → A orders, and the order of lines that are not numbers in
//! the numeric one, are `localeCompare`'s: they depend on the browser's locale
//! and its ICU data, so the caller passes the comparison in (ADR-0033 §3).

mod float;

use std::cmp::Ordering;
use std::collections::HashSet;

use serde::{Deserialize, Serialize};

use self::float::parse_float;

/// How the lines are ordered, `main`'s `SortMode`. The strings are what the
/// Tool saves.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum SortMode {
    /// By `localeCompare`, A first.
    #[default]
    Az,
    /// By `localeCompare`, Z first.
    Za,
    /// Shortest line first.
    LengthAsc,
    /// Longest line first.
    LengthDesc,
    /// By the number a line starts with, lines that are not numbers last.
    Numeric,
}

impl SortMode {
    /// Every mode, in the order the select lists them.
    pub const ALL: [Self; 5] = [
        Self::Az,
        Self::Za,
        Self::LengthAsc,
        Self::LengthDesc,
        Self::Numeric,
    ];

    /// The string the Tool saves for the mode, and the select's value.
    pub fn key(self) -> &'static str {
        match self {
            Self::Az => "az",
            Self::Za => "za",
            Self::LengthAsc => "length-asc",
            Self::LengthDesc => "length-desc",
            Self::Numeric => "numeric",
        }
    }

    /// The mode whose [`key`](Self::key) is `key`.
    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|mode| mode.key() == key)
    }
}

/// What to do with the lines before they are ordered, `main`'s
/// `TextSortOptions`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SortOptions {
    pub remove_duplicates: bool,
    pub remove_empty: bool,
    pub sort_mode: SortMode,
    pub trim_lines: bool,
}

/// The lines of a text, ordered, `main`'s `TextSortResult`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sorted {
    pub line_count_after: usize,
    pub line_count_before: usize,
    pub output: String,
}

/// What `String.prototype.trim` removes: `WhiteSpace` and `LineTerminator`.
/// Rust's `char::is_whitespace` has U+0085, which JavaScript's does not, and
/// lacks U+FEFF, which it has.
fn is_js_whitespace(c: char) -> bool {
    matches!(
        c,
        '\t' | '\n' | '\u{000B}' | '\u{000C}' | '\r' | ' ' | '\u{00A0}' | '\u{1680}' | '\u{2000}'
            ..='\u{200A}'
                | '\u{2028}'
                | '\u{2029}'
                | '\u{202F}'
                | '\u{205F}'
                | '\u{3000}'
                | '\u{FEFF}'
    )
}

/// `line.trim()`.
fn trim(line: &str) -> &str {
    line.trim_matches(is_js_whitespace)
}

/// `line.length`.
fn length(line: &str) -> usize {
    line.encode_utf16().count()
}

/// The lines of `text`: `text.replace(/\r\n/g, '\n').split('\n')`.
fn split(text: &str) -> Vec<String> {
    text.replace("\r\n", "\n")
        .split('\n')
        .map(str::to_owned)
        .collect()
}

/// A line and the number it starts with, `None` for `NaN`: read once, not on
/// every comparison.
type Keyed = (Option<f64>, String);

/// How the numeric order places `a` against `b`: by the number each starts
/// with, a line that does not start with one after those that do, and two such
/// lines by `locale_compare`. Two numbers `a - b` calls equal ("1" and "1.0",
/// two infinities) keep their order.
fn numeric(a: &Keyed, b: &Keyed, locale_compare: &impl Fn(&str, &str) -> Ordering) -> Ordering {
    match (a.0, b.0) {
        (None, None) => locale_compare(&a.1, &b.1),
        (None, Some(_)) => Ordering::Greater,
        (Some(_), None) => Ordering::Less,
        (Some(a), Some(b)) => a.partial_cmp(&b).unwrap_or(Ordering::Equal),
    }
}

/// `text` as its lines are kept and ordered by `options`, `main`'s
/// `sortAndProcessText`. A line is trimmed, then dropped if it is blank, then
/// dropped if an earlier line is the same, and the rest are ordered; lines the
/// order calls equal keep the order they had. `locale_compare` is what
/// `a.localeCompare(b)` says.
pub fn sort_and_process_text(
    text: &str,
    options: SortOptions,
    locale_compare: impl Fn(&str, &str) -> Ordering,
) -> Sorted {
    let mut lines = split(text);
    let line_count_before = lines.len();
    if options.trim_lines {
        for line in &mut lines {
            *line = trim(line).to_owned();
        }
    }
    if options.remove_empty {
        lines.retain(|line| !trim(line).is_empty());
    }
    if options.remove_duplicates {
        let mut seen = HashSet::new();
        lines.retain(|line| seen.insert(line.clone()));
    }
    match options.sort_mode {
        SortMode::Az => lines.sort_by(|a, b| locale_compare(a, b)),
        SortMode::Za => lines.sort_by(|a, b| locale_compare(b, a)),
        SortMode::LengthAsc => lines.sort_by_cached_key(|line| length(line)),
        SortMode::LengthDesc => {
            lines.sort_by_cached_key(|line| std::cmp::Reverse(length(line)));
        }
        SortMode::Numeric => {
            let mut keyed: Vec<Keyed> = lines
                .drain(..)
                .map(|line| (parse_float(&line), line))
                .collect();
            keyed.sort_by(|a, b| numeric(a, b, &locale_compare));
            lines = keyed.into_iter().map(|(_, line)| line).collect();
        }
    }
    Sorted {
        line_count_after: lines.len(),
        line_count_before,
        output: lines.join("\n"),
    }
}

/// How many lines `text` has, as the Tool counts them for its note:
/// `text.replace(/\r\n/g, '\n').split('\n').length`. A `\r\n` holds one `\n`,
/// so the count is the line feeds and one, with no copy of the text.
pub fn count_lines(text: &str) -> usize {
    text.bytes().filter(|&byte| byte == b'\n').count() + 1
}

#[cfg(test)]
mod tests;
