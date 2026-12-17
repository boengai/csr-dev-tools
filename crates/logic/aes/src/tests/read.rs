//! What is read: the versions, and what a blob that is wrong or damaged gives.

use super::*;

#[test]
fn what_is_encrypted_decrypts() {
    for text in [
        "hello",
        "こんにちは 🚀",
        "a\nb\tc",
        "  spaced  ",
        "{\"a\":1}",
    ] {
        assert_eq!(open(&seal(text, "hunter2"), "hunter2"), Ok(text.to_owned()));
    }
}

#[test]
fn a_v2_blob_is_derived_once_with_the_v2_rounds() {
    let blob = seal("hello", "pw");
    let model = Model::default();
    assert_eq!(now(decrypt(&model, &blob, "pw")), Ok("hello".to_owned()));
    let derived = model.derived.borrow();
    assert_eq!(derived.len(), 1);
    assert_eq!(derived[0].iterations, ITERATIONS_V2);
}

#[test]
fn a_legacy_blob_with_no_version_byte_decrypts_with_the_v1_rounds() {
    let blob = legacy("old secret", "pw", [9; SALT_LENGTH]);
    assert_eq!(open(&blob, "pw"), Ok("old secret".to_owned()));
}

#[test]
fn a_legacy_blob_whose_salt_begins_with_the_version_byte_is_tried_as_v2_then_v1() {
    let mut salt = [9; SALT_LENGTH];
    salt[0] = VERSION_V2;
    let blob = legacy("collides", "pw", salt);
    let model = Model::default();
    assert_eq!(now(decrypt(&model, &blob, "pw")), Ok("collides".to_owned()));
    let rounds: Vec<u32> = model
        .derived
        .borrow()
        .iter()
        .map(|key| key.iterations)
        .collect();
    assert_eq!(rounds, [ITERATIONS_V2, ITERATIONS_V1]);
}

#[test]
fn a_v2_blob_does_not_open_as_v1_under_the_wrong_password() {
    let blob = seal("hello", "pw");
    let model = Model::default();
    assert_eq!(now(decrypt(&model, &blob, "other")), Err(Failed));
    // It was tried as v2, then as v1, and both were refused.
    assert_eq!(model.derived.borrow().len(), 2);
}

#[test]
fn a_wrong_password_gives_nothing() {
    assert_eq!(open(&seal("hello", "right"), "wrong"), Err(Failed));
    assert_eq!(
        open(&legacy("hello", "right", [3; 16]), "wrong"),
        Err(Failed)
    );
    assert_eq!(open(&seal("hello", "right"), ""), Err(Failed));
}

#[test]
fn a_blob_cut_short_gives_nothing_at_every_length() {
    let bytes = atob(&seal("hello world", "pw")).unwrap();
    for length in 0..bytes.len() {
        assert_eq!(
            open(&btoa(&bytes[..length]), "pw"),
            Err(Failed),
            "cut to {length}"
        );
    }
    assert!(open(&btoa(&bytes), "pw").is_ok());
}

#[test]
fn a_blob_with_any_byte_changed_gives_nothing() {
    for (kind, blob) in [
        ("v2", seal("hello world", "pw")),
        ("v1", legacy("hello world", "pw", [4; 16])),
    ] {
        let bytes = atob(&blob).unwrap();
        for at in 0..bytes.len() {
            let mut changed = bytes.clone();
            changed[at] ^= 0x01;
            assert_eq!(open(&btoa(&changed), "pw"), Err(Failed), "{kind} byte {at}");
        }
    }
}

#[test]
fn a_blob_with_a_byte_added_gives_nothing() {
    let mut bytes = atob(&seal("hello", "pw")).unwrap();
    bytes.push(0);
    assert_eq!(open(&btoa(&bytes), "pw"), Err(Failed));
}

#[test]
fn what_is_not_base64_gives_nothing() {
    for input in ["!!! not base64 !!!", "a", "====", "é", "AAAA*"] {
        assert_eq!(open(input, "pw"), Err(Failed), "{input}");
    }
    let model = Model::default();
    assert_eq!(now(decrypt(&model, "!!!", "pw")), Err(Failed));
    assert!(model.derived.borrow().is_empty(), "no key is derived");
}

#[test]
fn an_empty_blob_gives_nothing_and_derives_nothing() {
    let model = Model::default();
    assert_eq!(now(decrypt(&model, "", "pw")), Err(Failed));
    assert!(model.derived.borrow().is_empty());
}

#[test]
fn base64_is_read_as_atob_reads_it() {
    let blob = seal("hello", "pw");
    let (head, tail) = blob.split_at(10);
    let spaced = format!(" {head}\n{tail} ");
    assert_eq!(open(&spaced, "pw"), Ok("hello".to_owned()));
    assert_eq!(
        open(blob.trim_end_matches('='), "pw"),
        Ok("hello".to_owned())
    );
}

// --- the text that comes out ---

#[test]
fn the_text_is_read_as_textdecoder_reads_it() {
    let model = Model::default();
    let salt = [5_u8; SALT_LENGTH];
    let iv = [6_u8; IV_LENGTH];
    let key = now(model.derive(b"pw", &salt, ITERATIONS_V2)).unwrap();
    // A byte order mark first, then an ill-formed byte.
    let plaintext = [0xef, 0xbb, 0xbf, b'a', 0xff, b'b'];
    let ciphertext = now(model.encrypt(&key, &iv, &plaintext)).unwrap();
    let blob = btoa(&blob_v2(&salt, &iv, &ciphertext));
    assert_eq!(open(&blob, "pw"), Ok("a\u{fffd}b".to_owned()));
}

#[test]
fn the_layout_has_the_lengths_main_uses() {
    assert_eq!((SALT_LENGTH, IV_LENGTH, TAG_LENGTH), (16, 12, 16));
    assert_eq!(VERSION_V2, 1);
    assert_eq!((ITERATIONS_V1, ITERATIONS_V2), (100_000, 600_000));
}
