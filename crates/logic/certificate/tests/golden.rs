//! The JSON that `develop`'s wasm build returned for each certificate in
//! `fixtures/`, before the split. React's wrapper serializes the same struct.
//! The certificates besides the first two of React's were made with openssl.

use logic_certificate::decode_pem;

fn assert_golden(pem: &str, expected: &str) {
    let dto = decode_pem(pem).expect("fixture should decode");
    let json = serde_json::to_string(&dto).expect("dto should serialize");
    assert_eq!(json, expected.trim_end());
}

macro_rules! golden {
    ($($name:ident),+ $(,)?) => {$(
        #[test]
        fn $name() {
            assert_golden(
                include_str!(concat!("fixtures/", stringify!($name), ".pem")),
                include_str!(concat!("fixtures/", stringify!($name), ".json")),
            );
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
);
