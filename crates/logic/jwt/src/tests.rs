//! `main`'s `jwt.spec.ts` and the JWT cases of `validation.spec.ts` and
//! `JwtDecoder.dom.spec.tsx`, case for case, and what the port bounds.

use super::*;

mod bounds;
mod exp;
mod parts;

/// `Base64URL` of `bytes`, written for the tests: the alphabet, no padding.
fn spell(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut out = String::new();
    for chunk in bytes.chunks(3) {
        let mut group = 0_u32;
        for place in 0..3 {
            group = group << 8 | u32::from(chunk.get(place).copied().unwrap_or(0));
        }
        for place in 0..=chunk.len() {
            let index = usize::try_from(group >> (18 - 6 * place) & 63).unwrap_or_default();
            out.push(char::from(ALPHABET[index]));
        }
    }
    out
}

/// A token of the JSON text of a header and of a payload.
fn token_of(header: &str, payload: &str) -> String {
    format!(
        "{}.{}.sig",
        spell(header.as_bytes()),
        spell(payload.as_bytes())
    )
}

/// Dates written as `en-US` in UTC writes them, for the one moment the tests ask
/// about; any other is not one they meant to ask about.
#[expect(
    clippy::unnecessary_wraps,
    reason = "a `Locale` answers with an `Option`"
)]
fn dates(ms: i64) -> Option<String> {
    Some(match ms {
        0 => "1/1/1970, 12:00:00 AM".to_owned(),
        1_516_239_022_000 => "1/18/2018, 1:30:22 AM".to_owned(),
        1_672_531_200_000 => "1/1/2023, 12:00:00 AM".to_owned(),
        1_735_689_600_000 => "1/1/2025, 12:00:00 AM".to_owned(),
        other => format!("ms {other}"),
    })
}

fn read(token: &str) -> Result<Decoded, Error> {
    decode(token, Some(1_704_067_200_000), &dates)
}

/// 2024-01-01T00:00:00Z anchors the relative cases.
const NOW_MS: i64 = 1_704_067_200_000;

fn expiry_of_payload(payload: &str, now: Option<i64>) -> Option<Expiry> {
    decode(&token_of("{}", payload), now, &dates)
        .unwrap()
        .expiry
}

const VALID_JWT: &str = "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJzdWIiOiIxMjM0NTY3ODkwIiwibmFtZSI6IkpvaG4gRG9lIiwiaWF0IjoxNTE2MjM5MDIyfQ.SflKxwRJSMeKKF2QT4fwpMeJf36POk6yJV_adQssw5c";
