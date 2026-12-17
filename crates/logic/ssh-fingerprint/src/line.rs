//! The line of an `authorized_keys` file, as `main`'s `parseAuthorizedKeysLine`
//! reads it: split on whitespace wherever it falls (a second line is more
//! words), the type first or after one word of options.

/// The types `main`'s `KNOWN_KEY_TYPES` holds.
const KNOWN_KEY_TYPES: [&str; 8] = [
    "ecdsa-sha2-nistp256",
    "ecdsa-sha2-nistp384",
    "ecdsa-sha2-nistp521",
    "sk-ecdsa-sha2-nistp256@openssh.com",
    "sk-ssh-ed25519@openssh.com",
    "ssh-dss",
    "ssh-ed25519",
    "ssh-rsa",
];

/// What a key line holds.
pub(crate) struct Parsed<'a> {
    pub(crate) comment: String,
    pub(crate) blob: &'a str,
    pub(crate) key_type: &'static str,
}

/// JavaScript's `\s`, which is also what `trim` removes.
fn is_space(c: char) -> bool {
    matches!(
        c,
        '\t' | '\n' | '\u{000B}' | '\u{000C}' | '\r' | ' ' | '\u{00A0}' | '\u{1680}' | '\u{2000}'
            ..='\u{200A}'
                | '\u{2028}'
                | '\u{2029}'
                | '\u{202F}'
                | '\u{205F}'
                | '\u{3000}'
                | '\u{FEFF}'
    )
}

/// `source` without the whitespace JavaScript's `trim` removes.
pub(crate) fn trim(source: &str) -> &str {
    source.trim_matches(is_space)
}

/// `/-----BEGIN.*PRIVATE KEY-----/`: both on one line, and `.` stops at each
/// of these. The first `BEGIN` of a line has the most line after it.
pub(crate) fn has_private_key(input: &str) -> bool {
    input
        .split(['\n', '\r', '\u{2028}', '\u{2029}'])
        .filter_map(|line| line.split_once("-----BEGIN"))
        .any(|(_, rest)| rest.contains("PRIVATE KEY-----"))
}

fn known(token: &str) -> Option<&'static str> {
    KNOWN_KEY_TYPES.into_iter().find(|name| *name == token)
}

/// The key of `input` (already trimmed), or nothing for a blank line, a
/// comment, or words that are not a type then a blob.
pub(crate) fn parse(input: &str) -> Option<Parsed<'_>> {
    if input.is_empty() || input.starts_with('#') {
        return None;
    }
    let words: Vec<&str> = input.split(is_space).filter(|w| !w.is_empty()).collect();
    let (first, second) = (words.first()?, words.get(1)?);
    // The type first, or one word of options before it.
    let (key_type, at) = match known(first) {
        Some(key_type) => (key_type, 1),
        None => (known(second)?, 2),
    };
    Some(Parsed {
        comment: words.get(at + 1..)?.join(" "),
        blob: words.get(at)?,
        key_type,
    })
}
