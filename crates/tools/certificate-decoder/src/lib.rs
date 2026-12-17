//! Certificate Decoder, `main`'s `src/components/feature/security/CertificateDecoder.tsx`
//! over `src/utils/certificate-decoder.ts`: a PEM-encoded X.509 certificate
//! read into its fields, one row each. It saves nothing, and its input is
//! untrusted: what is checked before the certificate is read, and what is shown
//! of it, are in the modules below. Every field is shown as text, never as markup.

mod input;
mod moment;
mod names;
mod rows;

use logic_certificate::decode_pem;
use registry::ToolKey;
use ui::components::field_list::Field;
use ui::entry::{ToolEntry, ToolView, Transformer};
use ui::shells::transformer::TransformerShellProps;

pub static ENTRY: ToolEntry<Transformer> = ui::tool_entry!(
    CertificateDecoder,
    extern "certificate_decoder" fn CertificateDecoderEntry() -> ToolView<Transformer>
);

#[expect(non_snake_case, reason = "ADR-0035 §7 names the entry so")]
fn CertificateDecoderEntry((): ()) -> ToolView<Transformer> {
    ToolView::transformer_code_noted(
        TransformerShellProps {
            title: ToolKey::CertificateDecoder.tool().name.to_owned(),
            description: Some(ToolKey::CertificateDecoder.tool().description.to_owned()),
            trigger_label: "Decode Certificate",
            source_label: "PEM certificate".to_owned(),
            source_placeholder: "-----BEGIN CERTIFICATE-----".to_owned(),
            result_label: "Certificate".to_owned(),
            result_placeholder: "Paste a PEM certificate to decode it".to_owned(),
            compute: |source| certificate_rows(source, platform::date::now().unwrap_or_default()),
        },
        rows::notices,
    )
}

/// The rows `main` makes of a certificate, read at `now` (milliseconds since
/// the epoch), or why there are none. Where the browser has no clock to read
/// (the native tests), the caller gives the epoch.
fn certificate_rows(source: &str, now: i64) -> Result<Vec<Field>, String> {
    let pem = input::checked(source)?;
    let certificate = decode_pem(pem).map_err(|_| input::UNRECOGNISED.to_owned())?;
    rows::rows(&certificate, now).ok_or_else(|| input::UNRECOGNISED.to_owned())
}

#[cfg(test)]
mod tests;
