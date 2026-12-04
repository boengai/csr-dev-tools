//! The rows `main`'s `toFields` makes of what the certificate says, and the
//! notice `main`'s `notices` draws from them.

use logic_certificate::CertificateDecodedDto;
use ui::components::field_list::Field;

use crate::moment::{parse_iso, relative};
use crate::names::format_name;

const VALIDITY: &str = "Validity";

/// The row for a moment: its date, and how far it is from `now`. A Copy takes
/// the date alone.
fn dated(label: &str, iso: &str, at: i64, now: i64) -> Field {
    let date = iso.get(..10).unwrap_or(iso);
    Field::new(label, format!("{date} ({})", relative(at, now))).copying(date)
}

/// What the validity row says. Only the valid wording starts with "Valid —",
/// and [`notices`] relies on that.
pub(crate) fn validity(not_before: i64, not_after: i64, now: i64) -> String {
    // A certificate that ends before it begins is neither valid nor merely
    // early or late.
    if not_before > not_after {
        "Malformed dates — notBefore is after notAfter".to_owned()
    } else if now < not_before {
        format!("Not yet valid — starts {}", relative(not_before, now))
    } else if now > not_after {
        format!("Expired — expired {}", relative(not_after, now))
    } else {
        format!("Valid — expires {}", relative(not_after, now))
    }
}

/// A row for each thing `main` shows of a certificate, then one for each of its
/// extensions. `None` for a date that is not one, which no certificate gives.
pub(crate) fn rows(certificate: &CertificateDecodedDto, now: i64) -> Option<Vec<Field>> {
    let not_before = parse_iso(&certificate.not_before)?;
    let not_after = parse_iso(&certificate.not_after)?;
    let key = if certificate.public_key_size > 0 {
        format!(
            "{} {} bits",
            certificate.public_key_algorithm, certificate.public_key_size
        )
    } else {
        certificate.public_key_algorithm.clone()
    };
    let mut rows = vec![
        Field::new(VALIDITY, validity(not_before, not_after, now)).without_copy(),
        Field::new("Subject", format_name(&certificate.subject)),
        Field::new("Issuer", format_name(&certificate.issuer)),
        Field::new("Serial Number", certificate.serial_number.clone()),
        dated("Not Before", &certificate.not_before, not_before, now),
        dated("Not After", &certificate.not_after, not_after, now),
        Field::new("Public Key", key),
        Field::new(
            "Signature Algorithm",
            certificate.signature_algorithm.clone(),
        ),
    ];
    rows.extend(certificate.extensions.iter().map(|extension| {
        let label = if extension.critical {
            format!("{} (critical)", extension.name)
        } else {
            extension.name.clone()
        };
        Field::new(label, extension.value.clone())
    }));
    Some(rows)
}

/// Said in the status slot beside a result: a certificate that has expired,
/// or has not begun, or ends before it begins still decodes, and says so.
pub(crate) fn notices(rows: &[Field]) -> Vec<String> {
    rows.iter()
        .find(|row| row.label == VALIDITY)
        .filter(|row| !row.value.starts_with("Valid —"))
        .map_or_default(|row| vec![row.value.clone()])
}
