//! Rewrites a PDF without its encryption, for Combine PDF (ADR-0037). lopdf
//! decrypts as it loads; this refuses the files where it can tell that lopdf
//! would damage the output.
//!
//! The crate installs the process's `log` logger (`failures.rs`), and nothing
//! else in the process may: with another logger in place, every encrypted file
//! is reported as [`DecryptError::DecryptionFailed`]. Nor may a build compile
//! `warn!` out with `log`'s `max_level_*` features: the listener would hear
//! nothing, and ciphertext would be written as a success.

mod default_filters;
mod dictionary;
mod embedded_files;
mod failures;
mod filters;
mod stream_filters;
#[cfg(test)]
mod testing;
mod write;

use std::fmt;

use lopdf::Document;

use crate::default_filters::ran_a_default_filter_as_rc4;
use crate::dictionary::{encryption_dictionary, none_filters};
use crate::embedded_files::has_embedded_file_decrypted_with_wrong_filter;
use crate::stream_filters::{
    has_object_stream_lopdf_cannot_unpack, has_stream_decrypted_with_wrong_filter,
};
use crate::write::write_decrypted;

/// Why a PDF could not be turned into an unencrypted one.
#[derive(Debug, PartialEq, Eq)]
pub enum DecryptError {
    /// The bytes are not a PDF lopdf can read, or it could not write them back.
    Unreadable,
    /// The file is encrypted and the empty password does not open it.
    PasswordRequired,
    /// lopdf would decrypt a stream with the document default instead of its
    /// own crypt filter, so it would come out scrambled or still encrypted.
    UnsupportedCryptFilter,
    /// lopdf could not decrypt part of the file, and left it encrypted.
    DecryptionFailed,
}

impl fmt::Display for DecryptError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            DecryptError::Unreadable => "not a readable PDF",
            DecryptError::PasswordRequired => "the PDF needs a password",
            DecryptError::UnsupportedCryptFilter => {
                "the PDF uses encryption this tool can't remove"
            }
            DecryptError::DecryptionFailed => "part of the PDF could not be decrypted",
        })
    }
}

/// Rewrite a PDF without its encryption.
///
/// lopdf decrypts with the empty user password while it loads, which covers
/// the common "owner password only" files. A file that needs a real user
/// password stays encrypted after the load and is reported, never written out.
///
/// lopdf reads a stream's own `/Crypt` filter only from a direct `/DecodeParms`
/// dictionary. Given any other form, or none, it decrypts the stream with the
/// document default, which scrambles a stream meant for another filter (a
/// clear `/Identity` one, say). Such a file is reported, not written out.
/// So is one with an embedded file lopdf would decrypt against its `/EFF`
/// filter, and one with a stream or string lopdf could not decrypt, which it
/// keeps as it was.
pub fn decrypt(bytes: &[u8]) -> Result<Vec<u8>, DecryptError> {
    let (loaded, all_decrypted) = failures::watch(|| Document::load_mem(bytes));
    let doc = loaded.map_err(|_| DecryptError::Unreadable)?;
    if doc.is_encrypted() {
        return Err(DecryptError::PasswordRequired);
    }
    if doc.encryption_state.is_some() && !all_decrypted {
        return Err(DecryptError::DecryptionFailed);
    }
    let dictionary = encryption_dictionary(bytes, &doc);
    let none_filters = none_filters(dictionary.as_ref());
    if ran_a_default_filter_as_rc4(&doc)
        || has_object_stream_lopdf_cannot_unpack(&doc)
        || has_stream_decrypted_with_wrong_filter(&doc, &none_filters)
        || has_embedded_file_decrypted_with_wrong_filter(&doc, dictionary.as_ref(), &none_filters)
    {
        return Err(DecryptError::UnsupportedCryptFilter);
    }
    write_decrypted(doc)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dictionary::find;
    use crate::testing::*;
    use lopdf::{Dictionary, Object, Stream};

    const LOCKED: &[u8] = include_bytes!("../../../../src/test/fixtures/pdf/locked.pdf");

    /// The decoded content stream of page 1, as text.
    fn page_one_content(pdf: &[u8]) -> String {
        let doc = Document::load_mem(pdf).unwrap();
        let page = *doc.get_pages().get(&1).unwrap();
        String::from_utf8_lossy(&doc.get_page_content(page)).into_owned()
    }

    /// Whether the raw bytes name an encryption dictionary. lopdf drops the
    /// trailer entry as it loads, so this reads the file itself.
    fn has_encrypt(pdf: &[u8]) -> bool {
        pdf.windows(8).any(|w| w == b"/Encrypt")
    }

    #[test]
    fn decrypts_every_empty_password_scheme() {
        let expected = page_one_content(PLAIN);
        assert!(expected.contains("Tj"), "fixture page 1 should draw text");
        for (name, bytes) in [
            ("rc4-128", RC4_128),
            ("aes-128", AES_128),
            ("aes-256", AES_256),
        ] {
            assert!(has_encrypt(bytes), "{name} fixture should be encrypted");
            let out = decrypt(bytes).unwrap();
            assert!(!has_encrypt(&out), "{name} output should carry no /Encrypt");
            assert_eq!(page_one_content(&out), expected, "{name}");
        }
    }

    #[test]
    fn leaves_a_plain_pdf_readable() {
        let out = decrypt(PLAIN).unwrap();
        assert_eq!(page_one_content(&out), page_one_content(PLAIN));
    }

    #[test]
    fn reports_a_file_that_needs_a_password() {
        assert_eq!(decrypt(LOCKED), Err(DecryptError::PasswordRequired));
    }

    /// RC4 by default (V4), with page 1's content left clear and exempted by
    /// `/Identity` in a `/DecodeParms` array. qpdf reads page 1 intact.
    const RC4_IDENTITY_ARRAY: &[u8] =
        include_bytes!("../../../../src/test/fixtures/pdf/rc4-identity-array.pdf");

    #[test]
    fn reports_a_clear_stream_lopdf_would_decrypt_with_the_default_filter() {
        assert_eq!(
            decrypt(RC4_IDENTITY_ARRAY),
            Err(DecryptError::UnsupportedCryptFilter)
        );
    }

    /// RC4 by default (V4), with a second filter `/ClearCF` of `/CFM /None`
    /// that page 1's clear content names in a `/DecodeParms` dictionary.
    /// pdf.js reads page 1 intact.
    const RC4_NONE_FILTER: &[u8] =
        include_bytes!("../../../../src/test/fixtures/pdf/rc4-none-filter.pdf");

    #[test]
    fn leaves_clear_a_stream_that_names_a_none_filter() {
        let out = decrypt(RC4_NONE_FILTER).unwrap();
        assert!(!has_encrypt(&out));
        assert_eq!(page_one_content(&out), page_one_content(PLAIN));
    }

    /// RC4 V4 whose `/StmF` default is a `/CFM /None` filter, with both pages'
    /// content clear. pdf.js reads both pages.
    const RC4_NONE_DEFAULT: &[u8] =
        include_bytes!("../../../../src/test/fixtures/pdf/rc4-none-default.pdf");

    #[test]
    fn reports_a_default_filter_lopdf_runs_as_rc4() {
        assert_eq!(
            decrypt(RC4_NONE_DEFAULT),
            Err(DecryptError::UnsupportedCryptFilter)
        );
    }

    #[test]
    fn passes_a_none_stream_default_no_stream_takes() {
        let out = decrypt(RC4_NONE_DEFAULT_UNUSED).unwrap();
        assert!(!has_encrypt(&out));
        assert_eq!(page_one_content(&out), page_one_content(PLAIN));
    }

    /// Overwrites every `from` with `to`, of the same length, so offsets hold.
    fn overwrite(bytes: &mut [u8], from: &[u8], to: &[u8]) {
        assert_eq!(from.len(), to.len());
        let mut at = 0;
        while let Some(found) = find(&bytes[at..], from) {
            bytes[at + found..at + found + to.len()].copy_from_slice(to);
            at += found + to.len();
        }
    }

    /// `rc4-none-filter.pdf` with a `/StrF` default `/CF` does not declare.
    fn undeclared_string_default() -> Vec<u8> {
        let mut bytes = RC4_NONE_FILTER.to_vec();
        overwrite(&mut bytes, b"/StrF /StdCF", b"/StrF /OffCF");
        bytes
    }

    #[test]
    fn reports_a_string_default_lopdf_ran_over_a_string() {
        assert_eq!(
            decrypt(&undeclared_string_default()),
            Err(DecryptError::UnsupportedCryptFilter)
        );
    }

    #[test]
    fn passes_a_string_default_in_a_file_with_no_strings() {
        // The only strings are the document information's: blank that object.
        let mut bytes = undeclared_string_default();
        let start = end_of(&bytes, 0, b"\n2 0 obj\n");
        let end = start + find(&bytes[start..], b"\nendobj").unwrap();
        bytes[start..end].fill(b' ');
        bytes[start..start + 5].copy_from_slice(b"<< >>");
        let out = decrypt(&bytes).unwrap();
        assert_eq!(page_one_content(&out), page_one_content(PLAIN));
        // A cross-reference stream's strings are never decrypted.
        let mut doc = Document::load_mem(&bytes).unwrap();
        let mut xref = Stream::new(Dictionary::new(), b"x".to_vec());
        xref.dict.set("Type", Object::Name(b"XRef".to_vec()));
        xref.dict.set("ID", Object::string_literal("id"));
        doc.add_object(xref);
        assert!(!ran_a_default_filter_as_rc4(&doc));
    }

    /// `/EFF /Identity` leaves embedded files clear, and page 1 holds one of 16
    /// bytes. pdf.js reads it intact. lopdf ignores `/EFF`: RC4 scrambles it.
    const RC4_CLEAR_ATTACHMENT: &[u8] =
        include_bytes!("../../../../src/test/fixtures/pdf/rc4-clear-attachment.pdf");

    /// The same under AES-128, where lopdf reads 16 bytes as an IV and nothing
    /// else, and empties it.
    const AES_128_CLEAR_ATTACHMENT: &[u8] =
        include_bytes!("../../../../src/test/fixtures/pdf/aes-128-clear-attachment.pdf");

    #[test]
    fn reports_a_clear_attachment_lopdf_would_damage() {
        for (name, bytes) in [
            ("rc4", RC4_CLEAR_ATTACHMENT),
            ("aes-128", AES_128_CLEAR_ATTACHMENT),
        ] {
            assert_eq!(
                decrypt(bytes),
                Err(DecryptError::UnsupportedCryptFilter),
                "{name}"
            );
        }
    }

    /// `aes-128.pdf` with the last byte of page 1's ciphertext cut off.
    const AES_128_BAD_LENGTH: &[u8] =
        include_bytes!("../../../../src/test/fixtures/pdf/aes-128-bad-length.pdf");

    #[test]
    fn reports_a_stream_lopdf_could_not_decrypt() {
        assert_eq!(
            decrypt(AES_128_BAD_LENGTH),
            Err(DecryptError::DecryptionFailed)
        );
    }

    /// Where `needle` first ends in `haystack`, from `from` on.
    fn end_of(haystack: &[u8], from: usize, needle: &[u8]) -> usize {
        from + find(&haystack[from..], needle).unwrap() + needle.len()
    }

    #[test]
    fn reports_a_stream_whose_padding_does_not_check_out() {
        // The last byte of page 1's ciphertext, flipped: a whole number of
        // blocks still, but the padding it decrypts to is wrong.
        let mut bytes = AES_128.to_vec();
        let object = end_of(&bytes, 0, b"\n6 0 obj\n");
        let data = end_of(&bytes, object, b"stream\n");
        bytes[data + 143] ^= 0xFF;
        assert_eq!(decrypt(&bytes), Err(DecryptError::DecryptionFailed));
    }

    #[test]
    fn reports_a_string_lopdf_could_not_decrypt() {
        // The document information's first string, one byte short. Spaces keep
        // every later offset, and a hex string ignores them.
        let mut bytes = AES_128.to_vec();
        let object = end_of(&bytes, 0, b"\n2 0 obj\n");
        let hex = end_of(&bytes, object, b" <");
        let close = end_of(&bytes, hex, b">") - 1;
        bytes[close - 2..close].copy_from_slice(b"  ");
        assert_eq!(decrypt(&bytes), Err(DecryptError::DecryptionFailed));
    }

    #[test]
    fn a_failed_file_does_not_taint_the_next() {
        assert!(decrypt(AES_128_BAD_LENGTH).is_err());
        assert!(decrypt(AES_128).is_ok());
    }

    #[test]
    fn reports_bytes_that_are_not_a_pdf() {
        assert_eq!(decrypt(b"not a pdf"), Err(DecryptError::Unreadable));
    }
}
