//! A flowchart arrow, `A --> B`, written in a sequence diagram.

use crate::text::{is_line_break, is_space, is_word, opens_line};

/// `A --> B` alone: the two names, with the space before, between and after.
struct Bare<'a> {
    lead: &'a str,
    from: &'a str,
    to: &'a str,
    /// Everything after the second name.
    rest: &'a str,
}

fn word_at(text: &str) -> Option<(&str, &str)> {
    let end = text.find(|c| !is_word(c)).unwrap_or(text.len());
    let (word, rest) = text.split_at_checked(end)?;
    (!word.is_empty()).then_some((word, rest))
}

fn bare_at(text: &str) -> Option<Bare<'_>> {
    let start = text.trim_start_matches(is_space);
    let lead = text.get(..text.len() - start.len())?;
    let (from, rest) = word_at(start)?;
    let rest = rest.trim_start_matches(is_space).strip_prefix("-->")?;
    let (to, rest) = word_at(rest.trim_start_matches(is_space))?;
    Some(Bare {
        lead,
        from,
        to,
        rest,
    })
}

/// Whether some line is a bare arrow. As in `main`, the space in it may run
/// over line breaks. Read from each `-->`, so a run of blank lines is read once.
pub(crate) fn has_bare_arrow(code: &str) -> bool {
    code.match_indices("-->").any(|(at, arrow)| {
        let before = code.get(..at).unwrap_or_default();
        let before = before.trim_end_matches(is_space);
        let lead = before.trim_end_matches(is_word);
        lead.len() < before.len()
            && opens_line(lead)
            && code.get(at + arrow.len()..).is_some_and(name_ends_line)
    })
}

/// Whether `text` is a name, and then nothing more on its line.
fn name_ends_line(text: &str) -> bool {
    word_at(text.trim_start_matches(is_space)).is_some_and(|(_, rest)| {
        let after = rest.trim_start_matches(is_space);
        let skipped = rest.get(..rest.len() - after.len());
        after.is_empty() || skipped.is_some_and(|space| space.contains(is_line_break))
    })
}

/// `code` with each line that is a bare arrow written as a message, `A->>B: `.
pub(crate) fn to_messages(code: &str) -> String {
    code.split('\n')
        .map(|line| match bare_at(line) {
            Some(Bare {
                lead,
                from,
                to,
                rest,
            }) if rest.trim_start_matches(is_space).is_empty() => {
                format!("{lead}{from}->>{to}: {rest}")
            }
            _ => line.to_owned(),
        })
        .collect::<Vec<_>>()
        .join("\n")
}
