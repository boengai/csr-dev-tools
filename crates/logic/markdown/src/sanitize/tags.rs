//! The passes that cut out elements by name.

use super::scan::{TagStarts, is_html_space, real_tag_starts, starts_with_ci, tag_end};

/// Can `bytes[at..]` be the end of a tag name: end of text, HTML whitespace,
/// `/` or `>`? (A name that goes on, as in `</stylesheet`, is another name.)
fn name_boundary_byte(bytes: &[u8], at: usize) -> bool {
    bytes
        .get(at)
        .is_none_or(|b| matches!(b, b' ' | b'\t' | b'\n' | b'\r' | 0x0c | b'/' | b'>'))
}

/// Does `input` hold `<name` (or `</name` when `closing`) as a whole tag name,
/// ASCII-case-insensitively? A byte scan with no allocation; it is a necessary
/// condition for the strippers below to match anything, so they skip text that
/// fails it. `name` is lower-case ASCII.
fn mentions_tag_ci(input: &str, name: &str, closing: bool) -> bool {
    let bytes = input.as_bytes();
    let name = name.as_bytes();
    let skip = if closing { 2 } else { 1 };
    for (lt, _) in input.match_indices('<') {
        let at = lt + skip;
        if closing && bytes.get(lt + 1) != Some(&b'/') {
            continue;
        }
        if bytes.len() >= at + name.len()
            && bytes[at..at + name.len()].eq_ignore_ascii_case(name)
            && name_boundary_byte(bytes, at + name.len())
        {
            return true;
        }
    }
    false
}

/// Does the whole tag name `name` (lower-case ASCII) start at `chars[at]`,
/// ignoring ASCII case? "Whole" means the next char ends a tag name
/// (see [`name_boundary_byte`]), so `<styles` is not `<style` and
/// `</stylesheet` does not close it. Compares in place, no allocation.
fn name_at(chars: &[char], at: usize, name: &str) -> bool {
    starts_with_ci(chars, at, name)
        && chars
            .get(at + name.len())
            .is_none_or(|&c| is_html_space(c) || matches!(c, '/' | '>'))
}

/// Index of the next `</name` at or after `from` that ends there (see
/// [`name_at`]), if any.
///
/// Only a `</` that `genuine` marks counts (see [`TagStarts`]): one inside a
/// comment, a quoted or unquoted attribute value, or the text of a raw-text
/// or text element is text to a browser, not the end of the element. `genuine`
/// also marks opening tags, so the `/` is checked here: `<xform>` is an opening
/// tag whose name ends in `form`, not a `</form>`.
fn find_closing_tag(chars: &[char], genuine: &[bool], from: usize, name: &str) -> Option<usize> {
    (from..chars.len())
        .find(|&j| genuine[j] && chars.get(j + 1) == Some(&'/') && name_at(chars, j + 2, name))
}

/// Remove `<tag ...>...</tag>` blocks (case-insensitive, whole tag names only).
pub(super) fn strip_element_with_content(input: String, tag: &str) -> String {
    if !mentions_tag_ci(&input, tag, false) {
        return input;
    }
    let chars: Vec<char> = input.chars().collect();
    let len = chars.len();
    let TagStarts {
        visible: real,
        genuine,
    } = real_tag_starts(&chars);
    let mut result = String::with_capacity(input.len());
    // Once a search finds no closer, none exists after any later opener
    // either; remember that instead of scanning to the end again each time.
    let mut no_closer_left = false;

    let mut i = 0;
    while i < len {
        // An opening tag, only where a browser reads one.
        if real[i] && name_at(&chars, i + 1, tag) {
            let next_idx = i + 1 + tag.len();
            // The content starts after the opening tag, so a `</tag` inside
            // its attribute values (`<form a=</form>`) is not a closer.
            let open_end = tag_end(&chars, next_idx);
            let found = if no_closer_left {
                None
            } else {
                find_closing_tag(&chars, &genuine, open_end, tag)
            };
            if found.is_none() {
                no_closer_left = true;
            }
            if let Some(close_start) = found {
                // Skip the rest of the closing tag
                i = tag_end(&chars, close_start + 2 + tag.len());
            } else {
                // No closing tag — strip to end of opening tag
                i = open_end;
            }
            continue;
        }
        result.push(chars[i]);
        i += 1;
    }
    result
}

/// Strip self-closing tag variants like `<tag/...>` or `<tag .../>`.
pub(super) fn strip_self_closing_tag(input: String, tag: &str) -> String {
    if !mentions_tag_ci(&input, tag, false) {
        return input;
    }
    let chars: Vec<char> = input.chars().collect();
    let len = chars.len();
    let real = real_tag_starts(&chars).visible;
    let mut result = String::with_capacity(input.len());

    let mut i = 0;
    while i < len {
        if real[i] && i + 1 + tag.len() < len && name_at(&chars, i + 1, tag) {
            // Skip the whole tag; a `>` inside a quoted value does not end it.
            i = tag_end(&chars, i + 1 + tag.len());
            continue;
        }
        result.push(chars[i]);
        i += 1;
    }
    result
}

/// Strip any form of a tag (opening, closing, self-closing).
pub(super) fn strip_tag_any_form(input: String, tag: &str) -> String {
    let after_open = strip_self_closing_tag(input, tag);
    // Also strip closing tags
    if !mentions_tag_ci(&after_open, tag, true) {
        return after_open;
    }
    let chars: Vec<char> = after_open.chars().collect();
    let len = chars.len();
    let real = real_tag_starts(&chars).visible;
    let mut result = String::with_capacity(after_open.len());

    let mut i = 0;
    while i < len {
        if real[i] && chars.get(i + 1) == Some(&'/') && name_at(&chars, i + 2, tag) {
            i = tag_end(&chars, i + 2 + tag.len());
            continue;
        }
        result.push(chars[i]);
        i += 1;
    }
    result
}
