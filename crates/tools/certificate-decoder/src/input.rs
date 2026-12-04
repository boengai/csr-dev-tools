//! What `main`'s `parsePemCertificate` asks of the text before it reads the
//! certificate, and the words it says when the text fails. The text is bounded
//! first, so nothing below reads more than 32,768 UTF-16 code units.

use ui::text::trim_js;

/// `main`'s `MAX_INPUT_LENGTH`, in the UTF-16 code units JavaScript's `length`
/// counts.
const MAX_INPUT_LENGTH: usize = 32_768;

const TOO_LARGE: &str = "Input too large. Certificates are typically under 4 KB.";
const PRIVATE_KEY: &str = "This appears to be a private key. Only paste certificates for security.";
const NOT_A_CERTIFICATE: &str =
    "This does not appear to be a certificate. Paste a PEM-encoded X.509 certificate.";
/// Also what the certificate says when it cannot be read at all: `main`'s
/// wasm wrapper turns every failure of the reading into it.
pub(crate) const UNRECOGNISED: &str = "Certificate format not recognized. Paste a PEM-encoded certificate (-----BEGIN CERTIFICATE-----)";

const BEGIN: &str = "-----BEGIN";

/// `source` trimmed as `main` trims it, or why it is not read as a certificate.
pub(crate) fn checked(source: &str) -> Result<&str, String> {
    let input = trim_js(source);
    check(input).map(|()| input)
}

/// Why `input`, already trimmed, is not read as a certificate, or `Ok` for text
/// that may be one. The order is `main`'s: size, then a private key, then a
/// PEM block that is not a certificate.
pub(crate) fn check(input: &str) -> Result<(), String> {
    // Counts one past the limit and no further, so a paste of any size is answered at once.
    if input.encode_utf16().take(MAX_INPUT_LENGTH + 1).count() > MAX_INPUT_LENGTH {
        return Err(TOO_LARGE.to_owned());
    }
    if has_private_key(input) {
        return Err(PRIVATE_KEY.to_owned());
    }
    if input.contains("-----BEGIN CERTIFICATE-----") {
        return Ok(());
    }
    Err(if has_labelled_block(input) {
        NOT_A_CERTIFICATE
    } else {
        UNRECOGNISED
    }
    .to_owned())
}

/// A JavaScript `.` matches none of these.
fn is_line_end(c: char) -> bool {
    matches!(c, '\n' | '\r' | '\u{2028}' | '\u{2029}')
}

/// `/-----BEGIN.*PRIVATE KEY-----/`: both on one line. The first `BEGIN` of a
/// line has the most line after it, so no other need be tried.
fn has_private_key(input: &str) -> bool {
    input.split(is_line_end).any(|line| {
        line.split_once(BEGIN)
            .is_some_and(|(_, rest)| rest.contains("PRIVATE KEY-----"))
    })
}

/// JavaScript's `\s`: the set `trim` removes.
fn is_space(c: char) -> bool {
    trim_js(c.encode_utf8(&mut [0; 4])).is_empty()
}

/// JavaScript's `\w`.
fn is_word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// `/-----BEGIN\s+(\w[\w\s]*\w)\s*-----/` found anywhere. After `BEGIN`, the
/// characters of `\w` and `\s` run as far as they go, and the five dashes must
/// be where they stop, because a dash is neither. The run is space, then a
/// label that starts with a word character and holds a second one, then any
/// space.
fn has_labelled_block(input: &str) -> bool {
    input.match_indices(BEGIN).any(|(at, _)| {
        let Some(after) = input.get(at + BEGIN.len()..) else {
            return false;
        };
        let end = after
            .find(|c: char| !is_word(c) && !is_space(c))
            .unwrap_or(after.len());
        let Some((run, rest)) = after.split_at_checked(end) else {
            return false;
        };
        let label = run.trim_start_matches(is_space);
        rest.starts_with("-----")
            && label.len() < run.len()
            && label.chars().filter(|c| is_word(*c)).count() >= 2
            && label.starts_with(is_word)
    })
}
