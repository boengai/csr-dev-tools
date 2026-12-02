//! `JSON.parse` reads `"\ud800"`, a surrogate with no partner, as it is.
//! `serde_json` refuses it, and a Rust `String` could not hold it. The Tool
//! reads it as U+FFFD, as String Escape does for the escape it unescapes.

/// `text` with each `\uXXXX` that is a surrogate with no partner written as
/// `\ufffd`. A high surrogate has a partner when a low one follows as
/// `\uXXXX`. An escaped backslash (`\\u...`) is not an escape.
pub(super) fn replace_lone(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some((before, tail)) = rest.split_once('\\') {
        out.push_str(before);
        out.push('\\');
        rest = match escape(tail) {
            Some((0xd800..0xdc00, high, after)) => {
                if let Some((low, end)) = partner(after) {
                    out.extend([high, "\\", low]);
                    end
                } else {
                    out.push_str("ufffd");
                    after
                }
            }
            Some((0xdc00..0xe000, _, after)) => {
                out.push_str("ufffd");
                after
            }
            Some((_, text, after)) => {
                out.push_str(text);
                after
            }
            // Another escape: the backslash and the character it escapes.
            None => {
                let mut chars = tail.chars();
                out.extend(chars.next());
                chars.as_str()
            }
        };
    }
    out.push_str(rest);
    out
}

/// The low surrogate that `text` starts with as `\uXXXX`, that text without
/// its backslash, and what follows.
fn partner(text: &str) -> Option<(&str, &str)> {
    match text.strip_prefix('\\').and_then(escape)? {
        (0xdc00..0xe000, low, end) => Some((low, end)),
        _ => None,
    }
}

/// The unit that the `uXXXX` at the start of `text` writes, that text, and
/// what follows it.
fn escape(text: &str) -> Option<(u16, &str, &str)> {
    let (escape, after) = text.split_at_checked(5)?;
    let digits = escape.strip_prefix('u')?;
    if !digits.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return None;
    }
    Some((u16::from_str_radix(digits, 16).ok()?, escape, after))
}

#[cfg(test)]
mod tests;
