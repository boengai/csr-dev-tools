//! What the Certificate Decoder shows of a PEM-encoded X.509 certificate.
//! No clock is read here: whether the certificate is in date is the caller's.

mod algorithms;
mod decode;
mod extensions;

pub use decode::{CertificateDecodedDto, DecodeError, decode_pem};
pub use extensions::ExtensionDto;
