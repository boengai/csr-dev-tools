//! What is escaped, and what is cut out of raw HTML blocks.
//!
//! The raw HTML passes work on the text, not on a parsed document, and they do
//! not catch everything. Their output must be sanitized again before it is
//! inserted into a page.

mod attributes;
mod scan;
mod tags;
#[cfg(test)]
mod tests;

use attributes::{neuter_dangerous_uris, strip_event_handlers};
use tags::{strip_element_with_content, strip_self_closing_tag, strip_tag_any_form};

pub(crate) fn escape_html(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#x27;"),
            _ => out.push(c),
        }
    }
    out
}

/// Sanitize a URL: neuter javascript:, vbscript: and data: URIs.
///
/// `url` is a raw URL here (it is escaped by `escape_attr` afterwards, so a
/// literal `&#9;` stays text), hence no character-reference decoding.
pub(crate) fn sanitize_url(url: &str) -> String {
    if has_dangerous_scheme(url, false) {
        "#".to_string()
    } else {
        url.to_string()
    }
}

/// Decode the character reference that starts at `chars[i]` (which is `&`).
/// Returns the char and the index after the reference; a lone `&` that does
/// not start a reference is returned as is. Covers numeric references (decimal
/// and hex, with or without the `;`, any number of leading zeros) and the
/// named ones that can spell or hide a scheme. O(1) per call apart from the
/// digit run it consumes.
fn decode_char_ref(chars: &[char], i: usize) -> (char, usize) {
    let lone = ('&', i + 1);
    let at = |k: usize| chars.get(k).copied();
    if at(i + 1) == Some('#') {
        let (radix, mut k): (u32, usize) = if matches!(at(i + 2), Some('x' | 'X')) {
            (16, i + 3)
        } else {
            (10, i + 2)
        };
        let digits_start = k;
        let (value, count) = chars
            .get(k..)
            .unwrap_or_default()
            .iter()
            .map_while(|c| c.to_digit(radix))
            .fold((0_u32, 0_usize), |(value, count), digit| {
                (value.saturating_mul(radix).saturating_add(digit), count + 1)
            });
        k += count;
        if k == digits_start {
            return lone;
        }
        if at(k) == Some(';') {
            k += 1;
        }
        // NUL, surrogates and out-of-range values become U+FFFD.
        let c = char::from_u32(value)
            .filter(|&c| c != '\0')
            .unwrap_or('\u{FFFD}');
        return (c, k);
    }

    // A name is given up on after nine characters.
    let named = chars.get(i + 1..).unwrap_or_default();
    let k = i
        + 1
        + named
            .iter()
            .take(9)
            .take_while(|c| c.is_ascii_alphanumeric())
            .count();
    let name: String = chars[i + 1..k].iter().collect();
    if at(k) == Some(';') {
        let c = match name.as_str() {
            "Tab" => '\t',
            "NewLine" => '\n',
            "colon" => ':',
            "lpar" => '(',
            "rpar" => ')',
            "amp" | "AMP" => '&',
            _ => return lone,
        };
        return (c, k + 1);
    }
    // Legacy `&amp` without `;` (not when `=` follows, in an attribute).
    if matches!(name.as_str(), "amp" | "AMP") && at(k) != Some('=') {
        return ('&', k);
    }
    lone
}

/// Would a browser resolve `value` to a `javascript:`, `vbscript:` or `data:` URL?
///
/// Looks at the value the way the browser does before it reads the scheme:
/// character references decoded (only for an attribute value, `decode_refs`),
/// ASCII tab/LF/CR removed anywhere, leading C0 controls and U+0020 skipped
/// (WHATWG URL parsing: "remove any leading and trailing C0 control or space",
/// "remove all ASCII tab or newline"), then ASCII-lower-cased. Unicode
/// whitespace such as U+00A0 is *not* skipped: the scheme-start state needs an
/// ASCII letter first, so `\u{a0}data:x` has no scheme and is a relative path,
/// and treating it as `data:` would break a safe link. Only this decision uses
/// the normalised copy; the caller
/// keeps the original text when the value is benign. Reads just enough of the
/// value to see the longest scheme, so it is linear in the worst case.
fn has_dangerous_scheme(value: &str, decode_refs: bool) -> bool {
    const SCHEMES: [&str; 3] = ["javascript:", "vbscript:", "data:"];
    let chars: Vec<char> = value.chars().collect();
    let mut i = 0;
    // Every char read takes at least one of `chars`.
    let decoded = std::iter::from_fn(|| {
        let c = *chars.get(i)?;
        let (c, next) = if decode_refs && c == '&' {
            decode_char_ref(&chars, i)
        } else {
            (c, i + 1)
        };
        i = next;
        Some(c)
    })
    .take(chars.len());
    // Only the longest scheme's worth of chars matters.
    let head: String = decoded
        .filter(|c| !matches!(c, '\t' | '\n' | '\r'))
        .skip_while(|&c| c <= ' ')
        .take("javascript:".len())
        .map(|c| c.to_ascii_lowercase())
        .collect();
    SCHEMES.iter().any(|scheme| head.starts_with(scheme))
}

/// Sanitize HTML content by stripping dangerous tags and attributes.
///
/// Every scan below walks the original text by `char` index while reading a
/// lower-cased copy, so the copy must keep the same chars at the same
/// positions: it is lowered with `to_ascii_lowercase()`, never `to_lowercase()`
/// (`İ` lowercases to two chars and shifts every later index; issue #328).
/// HTML tag and attribute names are ASCII-case-insensitive, so ASCII-only
/// folding is also what a browser does.
pub(crate) fn sanitize_html(html: &str) -> String {
    sanitize_with_limit(html, MAX_SANITIZE_PASSES)
}

/// How many times [`sanitize_html`] re-runs its passes before giving up.
const MAX_SANITIZE_PASSES: usize = 8;

/// Run [`sanitize_pass`] until its output stops changing.
///
/// Removing something can join the text around it into new markup (a literal
/// `<` before a deleted `<!x>` and the letters `iframe`, a stripped element
/// between `<` and `script`), and that new markup was not there when the
/// forbidden elements were stripped. Sanitizing is only done when one more
/// pass changes nothing: then the output is, by construction, what the passes
/// accept. Each pass is linear, so the loop is bounded by `max_passes`; if the
/// text is still changing after that, or has grown past [`MAX_GROWTH`], it is
/// not trusted and every `<` is escaped, which makes whatever is left inert
/// text.
fn sanitize_with_limit(html: &str, max_passes: usize) -> String {
    settle(html, max_passes, sanitize_pass)
}

/// [`sanitize_with_limit`] for any `pass`, which the tests give one that never
/// settles or that grows the text.
fn settle(html: &str, max_passes: usize, pass: impl Fn(&str) -> String) -> String {
    let mut current = html.to_string();
    for _ in 0..max_passes {
        let next = pass(&current);
        if next == current {
            return current;
        }
        if grew_too_much(html.len(), next.len()) {
            break;
        }
        current = next;
    }
    current.replace('<', "&lt;")
}

/// How many times as long as its input the sanitized text may be. The passes
/// only remove text, except for a `<` that becomes `&lt;`, which is four chars
/// for one.
const MAX_GROWTH: usize = 4;

/// Whether `output_len` is more than the passes can make of `input_len`. It
/// never is, so a pass that does this is wrong, and what it made is not kept.
fn grew_too_much(input_len: usize, output_len: usize) -> bool {
    output_len > input_len.saturating_mul(MAX_GROWTH)
}

/// Elements stripped together with their content: script, iframe, object,
/// form, svg, and the raw-text elements (style, xmp, noembed, noframes,
/// noscript, plaintext). Browsers do not decode entities in the raw-text ones,
/// so their `<` cannot be escaped safely; they go whole, like the others.
const STRIP_WITH_CONTENT: [&str; 11] = [
    "script",
    "iframe",
    "object",
    "form",
    "svg",
    "style",
    "xmp",
    "noembed",
    "noframes",
    "noscript",
    "plaintext",
];

/// Void / self-closing elements stripped in any form: embed, base, meta.
const STRIP_ANY_FORM: [&str; 3] = ["embed", "base", "meta"];

/// One round of stripping forbidden elements, event handlers and URI schemes.
///
/// Every stripper takes and returns the owned text and gives it back as is
/// when it holds nothing to strip, so a block with no forbidden element costs
/// a few byte scans per name, not a copy and a tokenizer walk each.
fn sanitize_pass(html: &str) -> String {
    let mut result = html.to_string();

    for tag in STRIP_WITH_CONTENT {
        // `<tag ...>...</tag>`, then the self-closing variants like `<svg/onload=...>`.
        result = strip_element_with_content(result, tag);
        result = strip_self_closing_tag(result, tag);
    }

    for tag in STRIP_ANY_FORM {
        result = strip_tag_any_form(result, tag);
    }

    // Strip on* event handler attributes
    result = strip_event_handlers(&result);

    // Neuter javascript: and data: URIs in remaining attributes
    result = neuter_dangerous_uris(&result);

    result
}
