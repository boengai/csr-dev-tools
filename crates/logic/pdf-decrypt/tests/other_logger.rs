//! `log` takes one logger a process, and each file here runs in a process of
//! its own. When another logger got there first, the listener can't hear
//! lopdf, so no decrypted file can be trusted (ADR-0037).

use log::{Log, Metadata, Record};
use logic_pdf_decrypt::{DecryptError, decrypt};

struct Other;

impl Log for Other {
    fn enabled(&self, _: &Metadata) -> bool {
        false
    }

    fn log(&self, _: &Record) {}

    fn flush(&self) {}
}

#[test]
fn refuses_every_encrypted_file_when_it_cannot_listen() {
    assert!(log::set_logger(&Other).is_ok());
    // Each of these decrypts when the listener is the logger (golden.rs).
    for bytes in [
        &include_bytes!("../../../../src/test/fixtures/pdf/rc4-128.pdf")[..],
        include_bytes!("../../../../src/test/fixtures/pdf/aes-128.pdf"),
        include_bytes!("../../../../src/test/fixtures/pdf/aes-256-objstm.pdf"),
        include_bytes!("../../../../src/test/fixtures/pdf/rc4-none-filter.pdf"),
    ] {
        assert_eq!(decrypt(bytes), Err(DecryptError::DecryptionFailed));
    }
    // Nothing is decrypted in a plain file, so there is nothing to hear.
    let plain = include_bytes!("../../../../src/test/fixtures/pdf/plain.pdf");
    let golden = include_bytes!("fixtures/golden/plain.pdf");
    assert_eq!(decrypt(plain).as_deref(), Ok(&golden[..]));
}
