//! What lopdf makes of a clear attachment, and what the crate reads of that.

use std::collections::BTreeSet;

use lopdf::Document;

use super::build::*;
use super::object_stream::object_stream_file;
use crate::dictionary::encryption_dictionary;
use crate::embedded_files::{EmbeddedFiles, embedded_files};
use crate::testing::*;
use crate::{decrypt, failures};

#[test]
fn keeps_a_clear_attachment_lopdf_decrypts_without_a_warning() {
    // Clear bytes that are also a valid ciphertext of "secret": lopdf runs
    // the default over them, finds nothing wrong, and keeps the plain text.
    for method in [Method::Aes128, Method::Aes256] {
        let bytes = with_clear_attachment(&Build::clear(method), ciphertext_of_secret, no_tweak);
        let (loaded, report) = failures::watch(|| Document::load_mem(&bytes));
        assert!(
            report.decrypted_all(),
            "{method:?}: the trap needs no warning"
        );
        let loaded = loaded.unwrap();
        let seen = loaded
            .objects
            .values()
            .filter_map(|object| object.as_stream().ok())
            .find(|stream| stream.dict.has_type(b"EmbeddedFile"))
            .unwrap();
        assert_eq!(seen.content, b"secret", "{method:?}: lopdf decrypts it");
        let out = decrypt(&bytes).unwrap();
        let kept = attachments(&out);
        assert_eq!(kept.len(), 1);
        assert_ne!(kept[0], b"secret", "{method:?}");
        assert_eq!(kept[0].len() % 16, 0, "{method:?}: the ciphertext, whole");
    }
}

#[test]
fn reports_a_clear_attachment_lopdf_dropped() {
    // lopdf ends an object it decrypts at the first `endobj`, so it drops
    // an attachment that holds one. The other attachment is whole, and the
    // output would link to a file it doesn't have.
    for method in METHODS {
        let bytes = with_clear_attachment(
            &Build::clear(method),
            |_, _| attachment_bytes(20),
            |doc, _| {
                add_second_attachment(doc, b"text\nendobj\nmore text");
            },
        );
        let (loaded, _) = failures::watch(|| Document::load_mem(&bytes).unwrap());
        let embedded = loaded
            .objects
            .values()
            .filter(|object| {
                object
                    .as_stream()
                    .is_ok_and(|stream| stream.dict.has_type(b"EmbeddedFile"))
            })
            .count();
        assert_eq!(embedded, 1, "{method:?}: lopdf drops the second");
        assert!(decrypt(&bytes).is_err(), "{method:?}");
    }
}

#[test]
fn reports_an_untyped_attachment_whose_file_specification_is_in_an_object_stream() {
    let bytes = object_stream_file(false, &attachment_bytes(20));
    let doc = Document::load_mem(&bytes).unwrap();
    let dictionary = encryption_dictionary(&bytes, &doc);
    assert_eq!(
        embedded_files(&doc, dictionary.as_ref(), &BTreeSet::new()),
        EmbeddedFiles::Refused
    );
    assert!(decrypt(&bytes).is_err());
}
