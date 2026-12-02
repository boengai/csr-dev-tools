//! The passes over attributes.

use super::has_dangerous_scheme;
use super::scan::{Attr, TEXT_ELEMENTS, comment_end, find_closer, is_html_space, scan_tag};

/// What to do with one attribute found by [`rewrite_attributes`].
enum AttrEdit {
    Keep,
    Drop,
    /// Keep the attribute but replace its value with `#`.
    NeuterValue,
}

/// Walk every tag in `input` and rewrite its attributes.
///
/// This is a small HTML tokenizer, not a substring search, and it is built so
/// that nothing it reads can be hidden from it by what came before:
///
/// * Text is copied untouched. `<` + letter, or `</` + letter, opens a tag
///   whose attributes go through [`scan_tag`]; `decide(name, value)` sees the
///   ASCII-lower-cased attribute name and its value (quotes removed) and
///   returns the edit. A tag that never closes is dropped (a browser drops it
///   at the end of the input too), so a half-open quote cannot carry over into
///   whatever is concatenated after this fragment.
/// * Quote state only exists inside a tag. A real comment (`<!-- ... -->`) is
///   copied verbatim and ends where the HTML tokenizer ends it; an unclosed
///   one is dropped. The other constructs that start with `<` and are not
///   tags (`<!DOCTYPE>`, `<![CDATA[`, `<?...?>`, `</ ...>`) are deleted up to
///   their first `>`. They are never kept, so their end cannot differ between
///   us and a browser (CDATA, for one, ends at `]]>` only inside `<math>`).
/// * The content of `<textarea>` and `<title>` is text to an HTML parser but
///   live markup inside `<math>`, which is decided by tree-building state we
///   do not have. Its `<` is written as `&lt;` up to the close tag, so it is
///   inert either way (and a literal `<img src="data:...">` typed into a
///   `<textarea>` shows as typed: those elements decode references). The
///   raw-text elements (`<style>`, `<xmp>`, ...) do not, so [`sanitize_pass`]
///   removes them with their content before this runs.
///
/// Everything is copied from the original chars, never re-derived from a
/// case-mapped copy (issue #328).
fn rewrite_attributes(input: &str, decide: impl Fn(&str, Option<&str>) -> AttrEdit) -> String {
    let chars: Vec<char> = input.chars().collect();
    let len = chars.len();
    let mut result = String::with_capacity(input.len());
    let mut i = 0;

    while i < len {
        if chars[i] != '<' || i + 1 >= len {
            result.push(chars[i]);
            i += 1;
            continue;
        }

        let next = chars[i + 1];
        let is_end_tag = next == '/' && i + 2 < len && chars[i + 2].is_ascii_alphabetic();
        if !(next.is_ascii_alphabetic() || is_end_tag) {
            i = copy_other_construct(&chars, i, &mut result);
            continue;
        }

        // Tag name: copied as is.
        let name_start = i;
        i += if is_end_tag { 2 } else { 1 };
        let tag_name_start = i;
        while i < len && !is_html_space(chars[i]) && !matches!(chars[i], '/' | '>') {
            i += 1;
        }
        let tag_name: String = chars[tag_name_start..i]
            .iter()
            .collect::<String>()
            .to_ascii_lowercase();

        let (attrs, end, closed) = scan_tag(&chars, i);
        if !closed {
            break;
        }
        result.extend(&chars[name_start..i]);
        let cursor = write_attributes(&chars, &attrs, i, &mut result, &decide);
        result.extend(&chars[cursor..end]);
        i = end;

        // A text element's content, up to its close tag, as inert text.
        if !is_end_tag && TEXT_ELEMENTS.contains(&tag_name.as_str()) {
            let stop = find_closer(&chars, i, &tag_name);
            for &c in &chars[i..stop] {
                if c == '<' {
                    result.push_str("&lt;");
                } else {
                    result.push(c);
                }
            }
            i = stop;
        }
    }
    result
}

/// What a `<` that does not start a tag becomes in `result`, for the one at
/// `at`, and where the text goes on. A comment is copied whole, or is gone if
/// it never closes. Doctypes, CDATA, processing instructions, bogus comments
/// and `</ x>` are deleted through the first `>`; a literal `<` just before
/// one would be joined to what follows into a new tag, so it is written as text
/// instead. Any other `<` is text.
fn copy_other_construct(chars: &[char], at: usize, result: &mut String) -> usize {
    let len = chars.len();
    let next = chars[at + 1];
    if next == '!' && at + 3 < len && chars[at + 2] == '-' && chars[at + 3] == '-' {
        return match comment_end(chars, at) {
            Some(end) => {
                result.extend(&chars[at..end]);
                end
            }
            None => len,
        };
    }
    if !matches!(next, '!' | '?' | '/') {
        result.push('<');
        return at + 1;
    }
    if result.ends_with('<') {
        result.pop();
        result.push_str("&lt;");
    }
    let mut i = at + 2;
    while i < len && chars[i] != '>' {
        i += 1;
    }
    (i + 1).min(len)
}

/// Writes the attributes of one tag as `decide` says, from `cursor`. Returns
/// where the tag's text goes on.
fn write_attributes(
    chars: &[char],
    attrs: &[Attr],
    mut cursor: usize,
    result: &mut String,
    decide: &impl Fn(&str, Option<&str>) -> AttrEdit,
) -> usize {
    for attr in attrs {
        result.extend(&chars[cursor..attr.start]);
        let name: String = chars[attr.start..attr.name_end]
            .iter()
            .collect::<String>()
            .to_ascii_lowercase();
        let value_text: Option<String> = attr
            .value
            .as_ref()
            .map(|v| chars[v.start..v.end].iter().collect());
        cursor = attr.end;
        match decide(&name, value_text.as_deref()) {
            AttrEdit::Keep => result.extend(&chars[attr.start..attr.end]),
            AttrEdit::Drop => {
                // Take the whitespace after a dropped attribute with it.
                while cursor < chars.len() && chars[cursor] == ' ' {
                    cursor += 1;
                }
            }
            AttrEdit::NeuterValue => neuter_value(chars, attr, result),
        }
    }
    cursor
}

/// Writes `attr` with its value replaced by `#`.
fn neuter_value(chars: &[char], attr: &Attr, result: &mut String) {
    let Some(v) = &attr.value else {
        result.extend(&chars[attr.start..attr.end]);
        return;
    };
    // Name, `=` and any whitespace around it, then the new value.
    let lead_end = if v.quote.is_some() {
        v.start - 1
    } else {
        v.start
    };
    result.extend(&chars[attr.start..lead_end]);
    match v.quote {
        Some(q) => {
            result.push(q);
            result.push('#');
            if v.closed {
                result.push(q);
            }
        }
        None => result.push('#'),
    }
}

/// Remove on* event handler attributes from HTML tags.
pub(super) fn strip_event_handlers(input: &str) -> String {
    rewrite_attributes(input, |name, _| {
        let b = name.as_bytes();
        if b.len() > 2 && b.starts_with(b"on") && b[2].is_ascii_alphabetic() {
            AttrEdit::Drop
        } else {
            AttrEdit::Keep
        }
    })
}

/// Replace javascript:, vbscript: and data: URIs in href/src attributes with #,
/// however the scheme is spelled (see [`has_dangerous_scheme`]).
pub(super) fn neuter_dangerous_uris(input: &str) -> String {
    rewrite_attributes(input, |name, value| {
        let Some(value) = value else {
            return AttrEdit::Keep;
        };
        // Exact names: `data-src` or `srcset` are not URL attributes.
        if !matches!(name, "href" | "src" | "xlink:href") {
            return AttrEdit::Keep;
        }
        if has_dangerous_scheme(value, true) {
            AttrEdit::NeuterValue
        } else {
            AttrEdit::Keep
        }
    })
}
