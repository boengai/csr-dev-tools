//! Files whose clear attachment comes out whole.

use lopdf::Document;

use super::build::*;
use super::object_stream::object_stream_file;
use crate::decrypt;
use crate::testing::*;

/// `/EFF /Identity` leaves embedded files clear, and page 1 holds one of 16
/// bytes. pdf.js reads it intact. lopdf ignores `/EFF`: RC4 scrambles it.
const RC4_CLEAR_ATTACHMENT: &[u8] =
    include_bytes!("../../../../../../src/test/fixtures/pdf/rc4-clear-attachment.pdf");

/// The same under AES-128, where lopdf reads 16 bytes as an IV and nothing
/// else, and empties it.
const AES_128_CLEAR_ATTACHMENT: &[u8] =
    include_bytes!("../../../../../../src/test/fixtures/pdf/aes-128-clear-attachment.pdf");

const ATTACHMENT_LENGTHS: [usize; 13] = [0, 1, 10, 15, 16, 17, 31, 32, 33, 47, 48, 64, 1000];

#[test]
fn decrypts_a_clear_attachment_whole() {
    let expected = page_one_content(PLAIN);
    for (name, bytes) in [
        ("rc4", RC4_CLEAR_ATTACHMENT),
        ("aes-128", AES_128_CLEAR_ATTACHMENT),
    ] {
        let out = decrypt(bytes).unwrap_or_else(|e| panic!("{name}: {e:?}"));
        assert_eq!(
            attachments(&out),
            vec![b"clear attachment".to_vec()],
            "{name}"
        );
        assert_eq!(page_one_content(&out), expected, "{name}");
    }
}

#[test]
fn decrypts_a_clear_attachment_of_any_length() {
    let expected = page_one_content(PLAIN);
    for method in METHODS {
        for length in ATTACHMENT_LENGTHS {
            let bytes = with_clear_attachment(
                &Build::clear(method),
                |_, _| attachment_bytes(length),
                no_tweak,
            );
            let out =
                decrypt(&bytes).unwrap_or_else(|e| panic!("{method:?}, {length} bytes: {e:?}"));
            assert_eq!(
                attachments(&out),
                vec![attachment_bytes(length)],
                "{method:?}, {length} bytes"
            );
            assert_eq!(page_one_content(&out), expected, "{method:?}");
            assert_eq!(mod_date(&out), MOD_DATE.as_bytes(), "{method:?}");
        }
    }
}

#[test]
fn decrypts_two_clear_attachments() {
    let bytes = with_clear_attachment(
        &Build::clear(Method::Rc4),
        |_, _| attachment_bytes(20),
        |doc, _| {
            add_second_attachment(doc, b"the second one");
        },
    );
    let mut kept = attachments(&decrypt(&bytes).unwrap());
    kept.sort();
    let mut expected = vec![attachment_bytes(20), b"the second one".to_vec()];
    expected.sort();
    assert_eq!(kept, expected);
}

#[test]
fn leaves_an_attachment_encrypted_as_the_default_alone() {
    // No `/EFF`, or one that runs the default's method: lopdf is right, and
    // the attachment is not taken from the file.
    for eff in [None, Some("StdCF")] {
        let build = Build {
            eff,
            ..Build::clear(Method::Aes128)
        };
        let out = decrypt(&with_clear_attachment(
            &build,
            ciphertext_of_secret,
            no_tweak,
        ))
        .unwrap();
        assert_eq!(attachments(&out), vec![b"secret".to_vec()], "{eff:?}");
    }
}

#[test]
fn decrypts_a_clear_attachment_in_an_object_stream_file() {
    for length in [0, 1, 15, 16, 17, 32, 33] {
        let bytes = object_stream_file(true, &attachment_bytes(length));
        let doc = Document::load_mem(&bytes).unwrap();
        assert!(doc.encryption_state.is_some() && doc.get_pages().len() == 1);
        let out = decrypt(&bytes).unwrap_or_else(|e| panic!("{length} bytes: {e:?}"));
        assert_eq!(
            attachments(&out),
            vec![attachment_bytes(length)],
            "{length}"
        );
    }
}
