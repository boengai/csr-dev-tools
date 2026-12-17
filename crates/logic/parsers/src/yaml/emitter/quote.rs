//! What a string needs to be written as a YAML scalar or key, and how.

/// `text` in double quotes, escaped so that it reads back as itself.
pub(super) fn double_quoted(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for c in text.chars() {
        match escape(c) {
            Some(escaped) => out.push_str(escaped),
            None if is_special(c) => out.push_str(&code_escape(c)),
            None => out.push(c),
        }
    }
    out.push('"');
    out
}

/// How a double-quoted scalar writes `c`, when it cannot be written as it is.
fn escape(c: char) -> Option<&'static str> {
    Some(match c {
        '\\' => "\\\\",
        '"' => "\\\"",
        '\n' => "\\n",
        '\r' => "\\r",
        '\t' => "\\t",
        '\0' => "\\0",
        '\u{85}' => "\\N",
        '\u{2028}' => "\\L",
        '\u{2029}' => "\\P",
        _ => return None,
    })
}

/// A character a YAML reader refuses, or reads as a line break, when it is
/// written as it is: a control character (this takes in U+0085), U+2028, U+2029,
/// the byte order mark and the two noncharacters after it. It is quoted, and
/// written as an escape.
fn is_special(c: char) -> bool {
    c.is_control()
        || matches!(
            c,
            '\u{2028}' | '\u{2029}' | '\u{feff}' | '\u{fffe}' | '\u{ffff}'
        )
}

/// `c` as `\xNN`, or `\uNNNN` when it is past U+00FF.
fn code_escape(c: char) -> String {
    let code = u32::from(c);
    if code <= 0xFF {
        format!("\\x{code:02X}")
    } else {
        format!("\\u{code:04X}")
    }
}

/// Whether a bare string would not read back as that string. With `reserved`, a
/// string that a YAML reader would read as another type, or as an alias, an
/// anchor or a tag, is quoted too (see [`super::EmitOptions::quote_reserved`]).
pub(super) fn needs_quoting(text: &str, reserved: bool) -> bool {
    if text.is_empty()
        || text.contains(['\n', '\r', '\t', '\0', ':', '#'])
        || text.contains(is_special)
    {
        return true;
    }
    // A plain scalar cannot start with an indicator, or with or end in a space:
    // it would read back as a collection, a block scalar or shorter. `&`, `*`
    // and `!` start an anchor, an alias and a tag: the formatter's reader keeps
    // them as text, and it writes them back as they were, so they are quoted
    // only when `reserved`.
    if text.starts_with([
        '[', ']', '{', '}', ',', '|', '>', '\'', '"', '%', '@', '`', '?',
    ]) || text == "-"
        || text.starts_with("- ")
        || text.starts_with(char::is_whitespace)
        || text.ends_with(char::is_whitespace)
    {
        return true;
    }
    // Quote what reads back as a boolean, null or number.
    if matches!(
        text,
        "true" | "false" | "True" | "False" | "TRUE" | "FALSE" | "null" | "Null" | "NULL" | "~"
    ) || text.parse::<f64>().is_ok()
    {
        return true;
    }
    reserved && is_reserved(text)
}

/// Would a YAML reader read `text` as another type, or as an alias, an anchor
/// or a tag? This is what a 1.1 reader (`PyYAML`) or a 1.2 reader makes of a
/// plain scalar beyond `true`, `null` and a decimal number.
fn is_reserved(text: &str) -> bool {
    if text.starts_with(['*', '!', '&']) {
        return true;
    }
    if matches!(
        text,
        "y" | "Y"
            | "yes"
            | "Yes"
            | "YES"
            | "n"
            | "N"
            | "no"
            | "No"
            | "NO"
            | "on"
            | "On"
            | "ON"
            | "off"
            | "Off"
            | "OFF"
            | "<<"
            | "="
    ) {
        return true;
    }
    let digits = text.strip_prefix(['-', '+']).unwrap_or(text);
    matches!(digits, ".inf" | ".Inf" | ".INF" | ".nan" | ".NaN" | ".NAN")
        || is_radix_number(digits)
        || is_underscored_number(digits)
        || is_date(text)
}

/// `0x1F`, `0o17`, `0b101`: a prefix, then digits of its base and underscores.
/// Only underscores count too: `PyYAML` reads `0x_` as a number, then fails on it.
fn is_radix_number(text: &str) -> bool {
    let Some((prefix, digits)) = text.split_at_checked(2) else {
        return false;
    };
    let radix = match prefix {
        "0x" | "0X" => 16,
        "0o" | "0O" => 8,
        "0b" | "0B" => 2,
        _ => return false,
    };
    !digits.is_empty() && digits.chars().all(|c| c == '_' || c.is_digit(radix))
}

/// `1_000`, `1_000.5`, `.1_2`: digits with underscores, which YAML 1.1 reads as
/// a number.
fn is_underscored_number(text: &str) -> bool {
    text.starts_with(|c: char| c == '.' || c.is_ascii_digit())
        && text.contains('_')
        && text.replace('_', "").parse::<f64>().is_ok()
}

/// `2024-01-15`: a date. A timestamp has a `:`, and is quoted for it.
fn is_date(text: &str) -> bool {
    let mut parts = text.split('-');
    let (Some(year), Some(month), Some(day), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return false;
    };
    let digits = |part: &str, lengths: std::ops::RangeInclusive<usize>| {
        lengths.contains(&part.len()) && part.bytes().all(|byte| byte.is_ascii_digit())
    };
    digits(year, 4..=4) && digits(month, 1..=2) && digits(day, 1..=2)
}

pub(super) fn escape_key(key: &str, reserved: bool) -> String {
    const SPECIAL: [char; 19] = [
        ':', '#', '{', '}', '[', ']', ',', '&', '*', '?', '|', '-', '<', '>', '!', '%', '@', '"',
        '\'',
    ];
    if key.contains(SPECIAL) || needs_quoting(key, reserved) {
        double_quoted(key)
    } else {
        key.to_string()
    }
}
