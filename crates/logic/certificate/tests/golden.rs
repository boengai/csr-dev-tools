//! The JSON that `develop`'s wasm build returned for each certificate in
//! `fixtures/`, before the split. React's wrapper serializes the same struct.
//! `self_signed_rsa` and `short_lived` were already there. The rest are openssl
//! certificates, or edits of their PEM text or bytes, each to reach one way of
//! reading them.

use logic_certificate::decode_pem;

macro_rules! golden {
    ($($name:ident),+ $(,)?) => {$(
        #[test]
        fn $name() {
            let pem = include_str!(concat!("fixtures/", stringify!($name), ".pem"));
            let expected = include_str!(concat!("fixtures/", stringify!($name), ".json"));
            let dto = decode_pem(pem).unwrap();
            assert_eq!(serde_json::to_string(&dto).unwrap(), expected.trim_end());
        }
    )+};
}

golden!(
    aki_issuer_only,
    all_extensions,
    broken_extensions,
    chain_ca,
    chain_leaf,
    ec_explicit,
    ed25519,
    ed448,
    empty_values,
    far_dates,
    names,
    no_extensions,
    old_dates,
    other_label,
    p224_sha224,
    p256,
    p384,
    p521,
    raw_names,
    rsa1024_sha1,
    rsa2048_md5,
    rsa3072_sha384,
    rsa4096_sha512,
    rsa_pss,
    secp256k1,
    self_signed_rsa,
    short_lived,
    trailing_bytes,
    two_blocks,
    version_one,
);
