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
    json.split('\n')
        .map(|line| {
            match claims
                .iter()
                .find(|(prefix, _)| line.starts_with(prefix.as_str()))
            {
                Some((_, seconds)) => format!("{line}  // {}", date_of(*seconds, locale)),
                None => line.to_owned(),
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}
