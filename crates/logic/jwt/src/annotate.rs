//! `formatPayloadWithTimestamps`: the payload's JSON with the date of each of
//! `exp`, `iat` and `nbf` that is a number after its line.

use crate::expiry::{Locale, date_of};
use crate::json::Object;

const TIMESTAMP_CLAIMS: [&str; 3] = ["exp", "iat", "nbf"];

/// `json` is the payload written by `JSON.stringify(payload, null, 2)`. A line
/// is annotated if it opens a property of that name at the top: two spaces and
/// the quoted name, as `main` tests it.
pub(crate) fn annotate(json: &str, payload: &Object, locale: Locale<'_>) -> String {
    let claims: Vec<(String, f64)> = TIMESTAMP_CLAIMS
        .into_iter()
        .filter_map(|claim| {
            let seconds = payload.get(claim)?.number()?;
            Some((format!("  \"{claim}\""), seconds))
        })
        .collect();
    if claims.is_empty() {
        return json.to_owned();
    }
    let mut out = String::with_capacity(json.len());
    for (place, line) in json.split('\n').enumerate() {
        if place > 0 {
            out.push('\n');
        }
        out.push_str(line);
        if let Some((_, seconds)) = claims
            .iter()
            .find(|(prefix, _)| line.starts_with(prefix.as_str()))
        {
            out.push_str("  // ");
            out.push_str(&date_of(*seconds, locale));
        }
    }
    out
}
