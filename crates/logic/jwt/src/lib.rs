//! JWT Decoder's decoding, `main`'s `src/utils/jwt.ts` and the `decode` of
//! `JwtDecoder.tsx`: a token's header and payload as JSON, its signature as it
//! is, and what its `exp` says.
//!
//! The token is untrusted, so what it asks is bounded: a token over
//! [`MAX_TOKEN_BYTES`], JSON nested deeper than [`MAX_DEPTH`] (V8's parser
//! stops at the depth of its own stack, which is not a number the page shares),
//! and a segment that would be written past 4 MiB (the indent grows with the
//! depth), are refused as a segment that cannot be decoded. Nothing here panics, and
//! nothing is read as markup: the result is text.

mod annotate;
mod base64url;
mod expiry;
mod json;
mod number;
mod stringify;

use std::fmt;

pub use expiry::{Locale, NO_DATE};
pub use json::MAX_DEPTH;

use json::{Object, Value};

/// The longest token read, in bytes: a megabyte, far past any token in use.
pub const MAX_TOKEN_BYTES: usize = 1 << 20;

/// Why a token was not decoded, in `main`'s words.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// Not three dot-separated segments of `Base64URL` characters.
    Shape,
    /// A header or a payload that is not a JSON object in UTF-8 `Base64URL`.
    Segments,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Shape => "Enter a valid JWT token (e.g., eyJhbGciOiJIUzI1NiJ9...)",
            Self::Segments => "JWT contains invalid header or payload — could not decode segments",
        })
    }
}

impl std::error::Error for Error {}

/// What `exp` says: the Expiry row's value, and whether it is expired.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Expiry {
    pub text: String,
    pub expired: bool,
}

/// A token read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Decoded {
    /// `None` for a payload with no numeric `exp`, and with no clock.
    pub expiry: Option<Expiry>,
    pub header: String,
    /// The payload's JSON with the date of `exp`, `iat` and `nbf` after them.
    pub payload: String,
    /// The payload's JSON as it is, which Copy takes.
    pub payload_json: String,
    /// The third segment, not verified.
    pub signature: String,
}

/// Whether `token` is three non-empty segments of `A-Z a-z 0-9 _ -`, as
/// `isValidJwt` says.
#[must_use]
pub fn has_shape(token: &str) -> bool {
    let mut segments = token.split('.');
    let mut count = 0;
    let all = segments.all(|segment| {
        count += 1;
        !segment.is_empty()
            && segment
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-')
    });
    all && count == 3
}

/// A segment as the JSON object it holds: UTF-8 without a byte order mark
/// (`TextDecoder` drops one), parsed.
fn object_of(segment: &str) -> Option<Object> {
    let bytes = base64url::decode(segment)?;
    let text = std::str::from_utf8(&bytes).ok()?;
    match json::parse(text.strip_prefix('\u{feff}').unwrap_or(text))? {
        Value::Object(object) => Some(object),
        _ => None,
    }
}

/// `token`, already trimmed, read at `now_ms` (`Date.now()`, or `None` where
/// there is no clock, which leaves out the expiry), with dates written by
/// `locale`.
///
/// # Errors
///
/// [`Error::Shape`] for a token that is not three segments of the alphabet,
/// and [`Error::Segments`] for one whose header or payload cannot be read.
pub fn decode(token: &str, now_ms: Option<i64>, locale: Locale<'_>) -> Result<Decoded, Error> {
    if !has_shape(token) {
        return Err(Error::Shape);
    }
    if token.len() > MAX_TOKEN_BYTES {
        return Err(Error::Segments);
    }
    let mut segments = token.split('.');
    let (Some(head), Some(body), Some(signature)) =
        (segments.next(), segments.next(), segments.next())
    else {
        return Err(Error::Shape);
    };
    let (Some(header), Some(payload)) = (object_of(head), object_of(body)) else {
        return Err(Error::Segments);
    };
    let (Some(header_json), Some(payload_json)) = (
        stringify::stringify(&header, stringify::MAX_OUTPUT_BYTES),
        stringify::stringify(&payload, stringify::MAX_OUTPUT_BYTES),
    ) else {
        return Err(Error::Segments);
    };
    Ok(Decoded {
        expiry: expiry_of(&payload, now_ms, locale),
        header: header_json,
        payload: annotate::annotate(&payload_json, &payload, locale),
        payload_json,
        signature: signature.to_owned(),
    })
}

fn expiry_of(payload: &Object, now_ms: Option<i64>, locale: Locale<'_>) -> Option<Expiry> {
    let seconds = payload.get("exp")?.number()?;
    let (text, expired) = expiry::status(seconds, now_ms?, locale);
    Some(Expiry { text, expired })
}

#[cfg(test)]
mod tests;
