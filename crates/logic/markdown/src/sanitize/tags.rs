//! The passes that cut out elements by name.

use super::scan::{TagStarts, is_html_space, real_tag_starts, starts_with_ci, tag_end};

/// Can `bytes[at..]` be the end of a tag name: end of text, HTML whitespace,
/// `/` or `>`? (A name that goes on, as in `</stylesheet`, is another name.)
pub(super) fn name_boundary_byte(bytes: &[u8], at: usize) -> bool {
    bytes
        .get(at)
        .is_none_or(|b| matches!(b, b' ' | b'\t' | b'\n' | b'\r' | 0x0c | b'/' | b'>'))
}

/// Does `input` hold `<name` (or `</name` when `closing`) as a whole tag name,
/// ASCII-case-insensitively? A byte scan with no allocation; it is a necessary
/// condition for the strippers below to match anything, so they skip text that
/// fails it. `name` is lower-case ASCII.
pub(super) fn mentions_tag_ci(input: &str, name: &str, closing: bool) -> bool {
    let bytes = input.as_bytes();
    let name = name.as_bytes();
    let skip = if closing { 2 } else { 1 };
    for (lt, _) in input.match_indices('<') {
        let at = lt + skip;
        if closing && bytes.get(lt + 1) != Some(&b'/') {
            continue;
        }
        if bytes
            .get(at..at + name.len())
            .is_some_and(|found| found.eq_ignore_ascii_case(name))
            && name_boundary_byte(bytes, at + name.len())
        {
            return true;
        }
    }
    false
}

/// Where the tag name `name` (lower-case ASCII) that starts at `chars[at]` ends,
/// if it is the whole name, ignoring ASCII case: the next char must end a tag
/// name (see [`name_boundary_byte`]), so `<styles` is not `<style` and
/// `</stylesheet` does not close it. Compares in place, no allocation.
pub(super) fn name_end(chars: &[char], at: usize, name: &str) -> Option<usize> {
    let end = at + name.len();
    let whole = starts_with_ci(chars, at, name)
        && chars
            .get(end)
            .is_none_or(|&c| is_html_space(c) || matches!(c, '/' | '>'));
    whole.then_some(end)
}

/// Where the name of the next `</name` at or after `from` ends, if there is one
/// (see [`name_end`]).
///
/// Only a `</` that `genuine` marks counts (see [`TagStarts`]): one inside a
/// comment, a quoted or unquoted attribute value, or the text of a raw-text
/// or text element is text to a browser, not the end of the element. `genuine`
/// also marks opening tags, so the `/` is checked here: `<xform>` is an opening
/// tag whose name ends in `form`, not a `</form>`.
pub(super) fn find_closing_tag(
    chars: &[char],
    genuine: &[bool],
    from: usize,
    name: &str,
) -> Option<usize> {
    (from..chars.len()).find_map(|j| {
        let slash = genuine[j] && chars.get(j + 1) == Some(&'/');
        slash.then(|| name_end(chars, j + 2, name)).flatten()
    })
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
    // Every turn moves forward, so there are no more turns than chars.
    for _ in 0..len {
        let Some(&here) = chars.get(i) else {
            break;
        };
        // An opening tag, only where a browser reads one.
        if real[i]
            && let Some(name_end) = name_end(&chars, i + 1, tag)
        {
            // The content starts after the opening tag, so a `</tag` inside
            // its attribute values (`<form a=</form>`) is not a closer.
            let open_end = tag_end(&chars, name_end);
            let found = if no_closer_left {
                None
            } else {
                find_closing_tag(&chars, &genuine, open_end, tag)
            };
            if found.is_none() {
                no_closer_left = true;
            }
            // Skip the rest of the closing tag, or with no closing tag, strip
            // to the end of the opening tag.
            i = found.map_or(open_end, |close_name_end| tag_end(&chars, close_name_end));
            continue;
        }
        result.push(here);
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
    // Every turn moves forward, so there are no more turns than chars.
    for _ in 0..len {
        let Some(&here) = chars.get(i) else {
            break;
        };
        if real[i]
            && let Some(name_end) = name_end(&chars, i + 1, tag).filter(|&end| end < len)
        {
            // Skip the whole tag; a `>` inside a quoted value does not end it.
            i = tag_end(&chars, name_end);
            continue;
        }
        result.push(here);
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
    // Every turn moves forward, so there are no more turns than chars.
    for _ in 0..len {
        let Some(&here) = chars.get(i) else {
            break;
        };
        if real[i]
            && chars.get(i + 1) == Some(&'/')
            && let Some(name_end) = name_end(&chars, i + 2, tag)
        {
            i = tag_end(&chars, name_end);
            continue;
        }
        result.push(here);
        i += 1;
    }
    result
}
