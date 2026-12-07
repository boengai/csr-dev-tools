//! What Regex Tester makes of a run, `main`'s `src/utils/regex.ts`. The
//! matching itself is the browser's `RegExp`, in the regex worker
//! (`crates/bridges/js/src/worker-regex.execute.ts`, which is `main`'s
//! `executeRegex`): here are the request it takes, the result it answers, the
//! highlighted text and the text Copy writes.
//!
//! `RegExp` counts a string in UTF-16 units, so a match's index and length are
//! read in them.

use serde::Deserialize;

/// One match, as the worker writes it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Match {
    pub full_match: String,
    /// The numbered groups. `None` is a group that took no part.
    pub groups: Vec<Option<String>>,
    /// Where the match starts, in UTF-16 units.
    pub index: usize,
    /// The named groups in the pattern's order, when it names any.
    pub named_groups: Option<Vec<(String, Option<String>)>>,
}

/// What the worker answers.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
pub struct Answer {
    /// There were more matches than the worker gives (5000).
    pub capped: bool,
    /// Why the pattern or a flag is no `RegExp`, in the browser's words.
    pub error: Option<String>,
    pub matches: Vec<Match>,
}

/// The worker's request, as JSON text.
#[must_use]
pub fn request(pattern: &str, flags: &str, text: &str) -> String {
    serde_json::json!({ "pattern": pattern, "flags": flags, "text": text }).to_string()
}

/// The worker's result read from its JSON text, or `None` for text that is no
/// result.
#[must_use]
pub fn read(json: &str) -> Option<Answer> {
    serde_json::from_str(json).ok()
}

/// A run of the tested text, highlighted or not.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Segment {
    pub is_match: bool,
    pub text: String,
}

/// Walks the tested text forward, counting in UTF-16 units.
struct Cursor<'a> {
    rest: &'a str,
    units: usize,
}

impl<'a> Cursor<'a> {
    /// The text from here up to the unit `end`. A character that `end` falls
    /// inside of, a surrogate pair, comes whole.
    fn up_to(&mut self, end: usize) -> &'a str {
        let mut bytes = 0;
        for character in self.rest.chars() {
            if self.units >= end {
                break;
            }
            self.units += character.len_utf16();
            bytes += character.len_utf8();
        }
        let (taken, rest) = self.rest.split_at(bytes);
        self.rest = rest;
        taken
    }
}

/// `text` cut at the matches, `main`'s `buildHighlightSegments`. A match of no
/// length highlights nothing. A match that ends or starts between the halves
/// of a surrogate pair leaves the character with the half before the cut,
/// which is how the browser draws `main`'s two halves.
#[must_use]
pub fn highlight(text: &str, matches: &[Match]) -> Vec<Segment> {
    let mut segments = Vec::new();
    let mut push = |is_match, part: &str| {
        if !part.is_empty() {
            segments.push(Segment {
                is_match,
                text: part.to_owned(),
            });
        }
    };
    let mut cursor = Cursor {
        rest: text,
        units: 0,
    };
    for found in matches {
        let length = found.full_match.encode_utf16().count();
        if length == 0 {
            continue;
        }
        push(false, cursor.up_to(found.index));
        push(true, cursor.up_to(found.index.saturating_add(length)));
    }
    push(false, cursor.rest);
    segments
}

/// A group as `main` writes it out: one that took no part is `undefined`.
fn written(value: Option<&String>) -> &str {
    value.map_or("undefined", String::as_str)
}

/// One match's lines.
fn lines((place, found): (usize, &Match)) -> String {
    let (number, text, index) = (place + 1, &found.full_match, found.index);
    let head = format!("Match {number}: \"{text}\" at index {index}");
    let groups = found.groups.iter().enumerate().map(|(group, value)| {
        let value = written(value.as_ref());
        format!("  Group {}: {value}", group + 1)
    });
    let named = found.named_groups.iter().flatten().map(|(name, value)| {
        let value = written(value.as_ref());
        format!("  {name}: {value}")
    });
    let all: Vec<String> = std::iter::once(head).chain(groups).chain(named).collect();
    all.join("\n")
}

/// The matches as Copy writes them, `main`'s `formatMatchesForCopy`.
#[must_use]
pub fn copy_text(matches: &[Match]) -> String {
    let each: Vec<String> = matches.iter().enumerate().map(lines).collect();
    each.join("\n\n")
}

#[cfg(test)]
mod tests;
