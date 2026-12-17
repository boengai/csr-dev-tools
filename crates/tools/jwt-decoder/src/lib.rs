//! JWT Decoder, `main`'s `src/components/feature/encoding/JwtDecoder.tsx`: a
//! token's header, payload and signature, and what its `exp` says. A token is a
//! credential, so it is not saved, and what it holds is shown as text, never as
//! markup.

use logic_jwt::{Decoded, Locale, decode};
use registry::ToolKey;
use ui::components::field_list::Field;
use ui::entry::{ToolEntry, ToolView, Transformer};
use ui::shells::transformer::{SourceButton, TransformerShellProps};
use ui::text::trim_js;

pub static ENTRY: ToolEntry<Transformer> = ui::tool_entry!(
    JwtDecoder,
    extern "jwt_decoder" fn JwtDecoderEntry() -> ToolView<Transformer>
);

const EXPIRY: &str = "Expiry";

/// A token that does not expire (`exp` is in the year 2286), so that Load
/// sample shows the decoding.
const SAMPLE: &str = "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJzdWIiOiIxMjM0NTY3ODkwIiwibmFtZSI6IkpvaG4gRG9lIiwiaWF0IjoxNTE2MjM5MDIyLCJleHAiOjk5OTk5OTk5OTl9.dummy-sig";

#[expect(non_snake_case, reason = "ADR-0035 §7 names the entry so")]
pub fn JwtDecoderEntry((): ()) -> ToolView<Transformer> {
    ToolView::transformer_code_source_button_noted(
        TransformerShellProps {
            title: ToolKey::JwtDecoder.tool().name.to_owned(),
            description: Some(ToolKey::JwtDecoder.tool().description.to_owned()),
            trigger_label: "Decode",
            source_label: "JWT Token".to_owned(),
            source_placeholder: "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9...".to_owned(),
            result_label: "Decoded".to_owned(),
            result_placeholder: "Paste a JWT to decode it".to_owned(),
            compute: |source| {
                let now = platform::date::now().ok();
                token_rows(source, now, &|ms| platform::date::locale_string(ms).ok())
            },
        },
        SourceButton {
            label: "Load sample",
            source: sample,
        },
        notices,
    )
}

#[expect(
    clippy::unnecessary_wraps,
    reason = "a SourceButton's source is a function of this type"
)]
fn sample() -> Option<String> {
    Some(SAMPLE.to_owned())
}

/// The rows `main`'s `decode` makes of a token read at `now_ms`: its expiry
/// (when it has one and there is a clock), then the header, the payload and the
/// signature.
fn token_rows(source: &str, now_ms: Option<i64>, locale: Locale<'_>) -> Result<Vec<Field>, String> {
    let Decoded {
        expiry,
        header,
        payload,
        payload_json,
        signature,
    } = decode(trim_js(source), now_ms, locale).map_err(|error| error.to_string())?;
    let expiry = expiry.map(|expiry| Field::new(EXPIRY, expiry.text).without_copy());
    Ok(expiry
        .into_iter()
        .chain([
            Field::new("Header", header),
            // Shown with readable dates; Copy takes the raw JSON.
            Field::new("Payload", payload).copying(payload_json),
            Field::new("Signature (not verified — client-side only)", signature),
        ])
        .collect())
}

/// An expired token decodes, and the status slot says it has expired. Only the
/// expired wording starts with "Expired".
fn notices(rows: &[Field]) -> Vec<String> {
    rows.iter()
        .find(|row| row.label == EXPIRY && row.value.starts_with("Expired"))
        .map(|row| row.value.clone())
        .into_iter()
        .collect()
}

#[cfg(test)]
mod tests;
