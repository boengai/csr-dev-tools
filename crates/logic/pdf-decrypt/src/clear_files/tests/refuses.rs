//! Files with a clear attachment that the crate refuses.

use lopdf::{Document, Object, ObjectId};

use super::build::*;
use crate::dictionary::find;
use crate::testing::*;
use crate::{DecryptError, decrypt};

#[test]
fn still_reports_a_page_lopdf_could_not_decrypt_beside_a_clear_attachment() {
    let cut_page = |doc: &mut Document, _: ObjectId| {
        let page = *doc.get_pages().get(&1).unwrap();
        let id = doc.get_page_contents(page)[0];
        let stream = doc.get_object_mut(id).unwrap().as_stream_mut().unwrap();
        let shorter = stream.content[..stream.content.len() - 1].to_vec();
        stream.set_content(shorter);
    };
    let bytes = with_clear_attachment(
        &Build::clear(Method::Aes128),
        |_, _| attachment_bytes(10),
        cut_page,
    );
    assert_eq!(decrypt(&bytes), Err(DecryptError::DecryptionFailed));
}

#[test]
fn reports_a_clear_attachment_that_names_encrypt() {
    // The copy that reads the attachment hides each `/Encrypt`, inside the
    // data too, so the bytes it reads are not the file's.
    for method in METHODS {
        let bytes = with_clear_attachment(
            &Build::clear(method),
            |_, _| b"%PDF-1.7 << /Encrypt 9 0 R >>".to_vec(),
            no_tweak,
        );
        assert_eq!(
            decrypt(&bytes),
            Err(DecryptError::DecryptionFailed),
            "{method:?}"
        );
    }
}

#[test]
fn reports_an_attachment_whose_dictionary_is_not_the_one_the_copy_reads() {
    // The copy hides a key named `Encrypt` in the stream's dictionary too,
    // so it is not the object lopdf loaded.
    let name_encrypt = |doc: &mut Document, id: ObjectId| {
        let stream = doc.get_object_mut(id).unwrap().as_stream_mut().unwrap();
        stream.dict.set("Encrypt", Object::Null);
    };
    let bytes = with_clear_attachment(
        &Build::clear(Method::Rc4),
        |_, _| attachment_bytes(20),
        name_encrypt,
    );
    assert_eq!(decrypt(&bytes), Err(DecryptError::DecryptionFailed));
}

#[test]
fn reports_an_attachment_an_eff_filter_other_than_identity_encrypts() {
    // `/EFF` names a real filter that is not the default: not applied here.
    let build = |eff| Build {
        method: Method::Aes128,
        extra: vec![("Rc4Only", rc4())],
        eff: Some(eff),
        typed: true,
    };
    for eff in ["Rc4Only", "Undeclared"] {
        for length in [20, 32] {
            let bytes =
                with_clear_attachment(&build(eff), |_, _| attachment_bytes(length), no_tweak);
            // A 20-byte one also fails AES, which is refused first.
            assert!(decrypt(&bytes).is_err(), "{eff}, {length} bytes");
        }
    }
}

#[test]
fn reports_a_clear_attachment_whose_filter_is_a_reference() {
    // It may name `/Crypt`, with a filter of its own that is not `/EFF`:
    // lopdf doesn't look, so the bytes may not be clear.
    for in_array in [false, true] {
        let indirect = |doc: &mut Document, id: ObjectId| {
            let filter = Object::Reference(doc.add_object(Object::Name(b"Crypt".to_vec())));
            let stream = doc.get_object_mut(id).unwrap().as_stream_mut().unwrap();
            let filter = if in_array {
                Object::Array(vec![filter])
            } else {
                filter
            };
            stream.dict.set("Filter", filter);
            stream.dict.set("DecodeParms", named("StdCF"));
        };
        let bytes = with_clear_attachment(
            &Build::clear(Method::Rc4),
            |_, _| attachment_bytes(20),
            indirect,
        );
        assert_eq!(
            decrypt(&bytes),
            Err(DecryptError::UnsupportedCryptFilter),
            "in an array: {in_array}"
        );
    }
}

#[test]
fn reports_a_stream_the_ef_entry_reaches_that_is_not_typed_embedded_file() {
    // pdf.js applies `/EFF` by `/Type`, the specification by `/EF`: the two
    // disagree, so which one the file means is not known.
    let build = Build {
        typed: false,
        ..Build::clear(Method::Rc4)
    };
    let bytes = with_clear_attachment(&build, |_, _| attachment_bytes(20), no_tweak);
    assert_eq!(decrypt(&bytes), Err(DecryptError::UnsupportedCryptFilter));
}

#[test]
fn reports_a_clear_attachment_with_no_length() {
    // The parser reads such a stream in a second pass, over a length it
    // does not have. Whatever it keeps is a guess.
    for method in [Method::Rc4, Method::Aes128] {
        let mut bytes =
            with_clear_attachment(&Build::clear(method), |_, _| attachment_bytes(20), no_tweak);
        let at = find(&bytes, b"/Length 20>>stream").expect("the attachment");
        bytes[at + b"/Lengt".len()] = b'x';
        assert_eq!(
            decrypt(&bytes),
            Err(DecryptError::DecryptionFailed),
            "{method:?}"
        );
    }
}

#[test]
fn reports_a_clear_attachment_with_a_real_length() {
    // An integral real is read in the second pass too, after lopdf
    // decrypted the stream (to nothing): the copy finds all the bytes
    // there, but not by the pass the decrypting load took.
    let real_length = |doc: &mut Document, id: ObjectId| {
        let stream = doc.get_object_mut(id).unwrap().as_stream_mut().unwrap();
        stream.dict.set("Length", Object::Real(20.0));
    };
    for method in [Method::Rc4, Method::Aes128] {
        let bytes = with_clear_attachment(
            &Build::clear(method),
            |_, _| attachment_bytes(20),
            real_length,
        );
        assert!(find(&bytes, b"/Length 20.0").is_some());
        assert_eq!(
            decrypt(&bytes),
            Err(DecryptError::DecryptionFailed),
            "{method:?}"
        );
    }
}

#[test]
fn reports_a_clear_attachment_whose_length_is_wrong() {
    // The data is not the `/Length` bytes the file says, so what the stream
    // holds is a guess.
    for method in [Method::Rc4, Method::Aes128] {
        let mut bytes =
            with_clear_attachment(&Build::clear(method), |_, _| attachment_bytes(20), no_tweak);
        let at = find(&bytes, b"/Length 20>>stream").expect("the attachment");
        let length = at + b"/Length ".len();
        bytes.splice(length..length + 2, b"19".iter().copied());
        assert!(decrypt(&bytes).is_err(), "{method:?}");
    }
}
