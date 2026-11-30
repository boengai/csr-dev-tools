//! How user text reaches the Typst source: escaped markup, string literals,
//! and link targets with a scheme the PDF may keep.

use pulldown_cmark::LinkType;

/// Schemes a link may keep in the PDF and its preview.
const ALLOWED_LINK_SCHEMES: [&str; 3] = ["http", "https", "mailto"];

/// The target to emit for a link, or `None` to keep only its text.
///
/// pulldown-cmark has already decoded entities and backslash escapes in
/// `dest_url`, so `java&#115;cript:` arrives here as `javascript:`. The scheme
/// (everything before the first `:` of the trimmed URL) must equal an allowed
/// scheme ignoring ASCII case; a URL with no `:` has no scheme and is dropped.
/// Email autolinks (`<a@b.c>`) carry a bare address, not a URI, so they get
/// `mailto:` and a percent-encoded address (RFC 6068): a `#` or `?` in the
/// local part would otherwise end the recipient.
pub(super) fn link_target(link_type: LinkType, dest_url: &str) -> Option<String> {
    let url = dest_url.trim();
    if link_type == LinkType::Email {
        return Some(format!("mailto:{}", percent_encode_address(url)));
    }
    let (scheme, _) = url.split_once(':')?;
    ALLOWED_LINK_SCHEMES
        .iter()
        .any(|allowed| scheme.eq_ignore_ascii_case(allowed))
        .then(|| url.to_string())
}

/// Percent-encode every byte of an email address except URI unreserved
/// characters and the `@` separator.
fn percent_encode_address(addr: &str) -> String {
    const HEX: [char; 16] = [
        '0', '1', '2', '3', '4', '5', '6', '7', '8', '9', 'A', 'B', 'C', 'D', 'E', 'F',
    ];
    let mut out = String::with_capacity(addr.len());
    for b in addr.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'_' | b'~' | b'@') {
            out.push(char::from(b));
        } else {
            out.push('%');
            out.extend([HEX[usize::from(b >> 4)], HEX[usize::from(b & 0x0F)]]);
        }
    }
    out
}

/// Escape text for Typst *markup* mode.
///
/// Typst's lexer treats `\` followed by any non-whitespace character as an
/// escape for that literal character (see typst-syntax `Lexer::backslash`),
/// so escaping is always safe. We escape every ASCII punctuation character
/// rather than an allow-list of "known" markup characters: besides the
/// obvious `# $ [ ] * _ \``, Typst markup also gives meaning to `<label>`,
/// `@ref`, `//` / `/*` comments, line-start `=`, `-`, `+`, `/`, `1.` and
/// shorthands (`~`, `--`, `...`), and `(` / `.` directly after an embedded
/// expression like `#link(..)[..]` continue that expression. The only
/// punctuation left unescaped is `'` and `"`, which merely become smart
/// quotes. `\u{..}` is unreachable because `u` is never escaped and a literal
/// `\` is always doubled.
pub(super) fn escape_typst(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        if c.is_ascii_punctuation() && c != '\'' && c != '"' {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

/// Render `s` as a Typst string literal (including the surrounding quotes).
pub(super) fn typst_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() => out.extend(c.escape_unicode()),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_ascii_punctuation_but_quotes_is_escaped() {
        assert_eq!(
            escape_typst("!\"#$%&'()*+,-./:;<=>?@[\\]^_`{|}~ aZ9é"),
            "\\!\"\\#\\$\\%\\&'\\(\\)\\*\\+\\,\\-\\.\\/\\:\\;\\<\\=\\>\\?\\@\\[\\\\\\]\\^\\_\\`\\{\\|\\}\\~ aZ9é"
        );
    }

    #[test]
    fn string_literals_escape_quotes_backslashes_and_controls() {
        assert_eq!(
            typst_str("a\\b\"c\nd\re\tf\u{1}g\u{7f}h\u{85}é'#"),
            "\"a\\\\b\\\"c\\nd\\re\\tf\\u{1}g\\u{7f}h\\u{85}é'#\""
        );
    }

    #[test]
    fn email_addresses_keep_only_unreserved_characters_and_the_at() {
        assert_eq!(
            percent_encode_address("Az09-._~@ +!é#?%"),
            "Az09-._~@%20%2B%21%C3%A9%23%3F%25"
        );
    }
}
