//! The text of a double-quoted scalar: the YAML 1.2 escapes, decoded in one
//! pass, so that one escape cannot make another.

/// `inner`, the text between the quotes, with its escapes decoded. An escape
/// that is not known, a bad `\x`, `\u` or `\U`, and a lone surrogate are errors,
/// and are not passed through as text.
pub(super) fn decode(inner: &str) -> Result<String, String> {
    let mut out = String::with_capacity(inner.len());
    let mut chars = inner.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        let escape = chars
            .next()
            .ok_or("a double-quoted scalar ends in a lone backslash")?;
        if escape == '\n' {
            // An escaped line break joins the lines, without the next line's
            // indent. A blank line after it is a line break of the text.
            loop {
                chars = chars.as_str().trim_start_matches([' ', '\t']).chars();
                let Some(rest) = chars.as_str().strip_prefix('\n') else {
                    break;
                };
                out.push('\n');
                chars = rest.chars();
            }
            continue;
        }
        out.push(escaped(escape, &mut chars)?);
    }
    Ok(out)
}

/// The character the escape `\escape` stands for; `\x`, `\u` and `\U` take
/// their digits from `chars`.
fn escaped(escape: char, chars: &mut std::str::Chars<'_>) -> Result<char, String> {
    Ok(match escape {
        '0' => '\0',
        'a' => '\u{7}',
        'b' => '\u{8}',
        't' | '\t' => '\t',
        'n' => '\n',
        'v' => '\u{b}',
        'f' => '\u{c}',
        'r' => '\r',
        'e' => '\u{1b}',
        ' ' | '"' | '/' | '\\' => escape,
        'N' => '\u{85}',
        '_' => '\u{a0}',
        'L' => '\u{2028}',
        'P' => '\u{2029}',
        'x' => char_from(hex_escape(chars, 'x', 2)?)?,
        'u' => unicode_escape(chars)?,
        'U' => char_from(hex_escape(chars, 'U', 8)?)?,
        other => {
            return Err(format!(
                "unknown escape `\\{other}` in a double-quoted scalar"
            ));
        }
    })
}

/// The character of `\u`, whose four digits are next. A JSON-style pair of
/// surrogates (`😀`) is one character.
fn unicode_escape(chars: &mut std::str::Chars<'_>) -> Result<char, String> {
    let unit = hex_escape(chars, 'u', 4)?;
    match unit {
        0xD800..=0xDBFF => {
            if chars.next() != Some('\\') || chars.next() != Some('u') {
                return Err(lone_surrogate(unit));
            }
            let low = hex_escape(chars, 'u', 4)?;
            if !(0xDC00..=0xDFFF).contains(&low) {
                return Err(lone_surrogate(unit));
            }
            char_from(0x1_0000 + ((unit - 0xD800) << 10) + (low - 0xDC00))
        }
        0xDC00..=0xDFFF => Err(lone_surrogate(unit)),
        _ => char_from(unit),
    }
}

/// The `count` hex digits after `\x`, `\u` or `\U`, as a number.
fn hex_escape(chars: &mut std::str::Chars<'_>, escape: char, count: usize) -> Result<u32, String> {
    let mut value = 0;
    for _ in 0..count {
        let digit = chars.next().and_then(|c| c.to_digit(16)).ok_or_else(|| {
            format!("`\\{escape}` in a double-quoted scalar needs {count} hex digits")
        })?;
        value = value * 16 + digit;
    }
    Ok(value)
}

fn char_from(code: u32) -> Result<char, String> {
    char::from_u32(code)
        .ok_or_else(|| format!("escape `{code:#X}` in a double-quoted scalar is not a character"))
}

fn lone_surrogate(unit: u32) -> String {
    format!("escape `\\u{unit:04X}` in a double-quoted scalar is half of a surrogate pair")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_each_escape() {
        assert_eq!(
            decode(r"\0\a\b\t\n\v\f\r\e").unwrap(),
            "\0\u{7}\u{8}\t\n\u{b}\u{c}\r\u{1b}"
        );
        assert_eq!(decode(r#"\"\/\\\ "#).unwrap(), "\"/\\ ");
        assert_eq!(decode(r"\N\_\L\P").unwrap(), "\u{85}\u{a0}\u{2028}\u{2029}");
        assert_eq!(decode(r"\x41é\U0001F600").unwrap(), "Aé😀");
        assert_eq!(decode(r"😀").unwrap(), "😀");
        assert_eq!(decode("a\\\tb").unwrap(), "a\tb");
    }

    #[test]
    fn an_escaped_line_break_joins_the_lines() {
        assert_eq!(decode("a \\\n   b").unwrap(), "a b");
        assert_eq!(decode("a\\\n\n\n  b").unwrap(), "a\n\nb");
        assert_eq!(decode("a\\\n \t\\ b").unwrap(), "a b");
    }

    #[test]
    fn says_why_an_escape_is_refused() {
        for (inner, mentions) in [
            (r"\q", "unknown escape `\\q`"),
            ("a\\", "ends in a lone backslash"),
            (r"\x4", "`\\x` in a double-quoted scalar needs 2 hex digits"),
            (
                r"\u12G4",
                "`\\u` in a double-quoted scalar needs 4 hex digits",
            ),
            (
                r"\U0001F60",
                "`\\U` in a double-quoted scalar needs 8 hex digits",
            ),
            (
                r"\U00110000",
                "escape `0x110000` in a double-quoted scalar is not a character",
            ),
            (
                r"\ud83d",
                "escape `\\uD83D` in a double-quoted scalar is half of a surrogate pair",
            ),
            (r"\ud83dA", "half of a surrogate pair"),
            (
                r"\ude00",
                "escape `\\uDE00` in a double-quoted scalar is half of a surrogate pair",
            ),
        ] {
            let error = decode(inner).unwrap_err();
            assert!(error.contains(mentions), "{inner}: {error}");
        }
    }
}
