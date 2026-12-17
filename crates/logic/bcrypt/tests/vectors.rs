//! Full hashes from other implementations, compared character by character.
//! Each salt is the hash's own, decoded with Node's base64, not by this crate.

use logic_bcrypt::{Cost, hash_password, verify_password};

struct Vector {
    password: &'static [u8],
    rounds: u32,
    salt: [u8; 16],
    hash: &'static str,
}

#[track_caller]
fn assert_reproduces(vectors: &[Vector]) {
    for vector in vectors {
        // `$2a$`, `$2b$` and `$2y$` name one algorithm here: we write `$2b$`.
        let hash =
            Cost::new(vector.rounds).map(|cost| hash_password(vector.password, cost, &vector.salt));
        let after_version = vector.hash.split_at(4).1;
        assert_eq!(hash.ok(), Some(format!("$2b${after_version}")));
        assert!(
            verify_password(vector.password, vector.hash),
            "{}",
            vector.hash
        );
        let mut wrong = vector.password.to_vec();
        wrong.insert(0, b'x');
        assert!(!verify_password(&wrong, vector.hash), "{}", vector.hash);
    }
}

const SALT_C: [u8; 16] = [
    0x10, 0x41, 0x04, 0x10, 0x41, 0x04, 0x10, 0x41, 0x04, 0x10, 0x41, 0x04, 0x10, 0x41, 0x04, 0x10,
];
const SALT_X: [u8; 16] = [
    0x65, 0x96, 0x59, 0x65, 0x96, 0x59, 0x65, 0x96, 0x59, 0x65, 0x96, 0x59, 0x65, 0x96, 0x59, 0x65,
];
const SALT_ABC: [u8; 16] = [
    0x71, 0xd7, 0x9f, 0x82, 0x18, 0xa3, 0x92, 0x59, 0xa7, 0xa2, 0x9a, 0xab, 0xb2, 0xdb, 0xaf, 0xc3,
];
const SALT_OK: [u8; 16] = [
    0x05, 0x03, 0x00, 0x85, 0xd5, 0xed, 0x4c, 0x17, 0x6b, 0x2a, 0xc3, 0xcb, 0xee, 0x47, 0x29, 0x1c,
];

/// From `wrapper.c` in Openwall's `crypt_blowfish` 1.3.
#[test]
fn reproduces_openwalls_vectors() {
    assert_reproduces(&[
        Vector {
            password: b"U*U",
            rounds: 5,
            salt: SALT_C,
            hash: "$2a$05$CCCCCCCCCCCCCCCCCCCCC.E5YPO9kmyuRGyh0XouQYb4YMJKvyOeW",
        },
        Vector {
            password: b"U*U*",
            rounds: 5,
            salt: SALT_C,
            hash: "$2a$05$CCCCCCCCCCCCCCCCCCCCC.VGOzA784oUp/Z0DY336zx7pLYAy0lwK",
        },
        Vector {
            password: b"U*U*U",
            rounds: 5,
            salt: SALT_X,
            hash: "$2a$05$XXXXXXXXXXXXXXXXXXXXXOAcXxm9kjPGEMsLznoKqmqw7tc8WCx4a",
        },
        Vector {
            password: b"",
            rounds: 5,
            salt: SALT_C,
            hash: "$2a$05$CCCCCCCCCCCCCCCCCCCCC.7uG0VCzI2bS7j6ymqJi9CdcdxiRTWNy",
        },
        // The bytes after the 72nd are ignored.
        Vector {
            password: b"0123456789abcdefghijklmnopqrstuvwxyz\
                ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789chars after 72 are ignored",
            rounds: 5,
            salt: SALT_ABC,
            hash: "$2a$05$abcdefghijklmnopqrstuu5s2v8.iXieOjg/.AySBTTZIIVFJeBui",
        },
    ]);
}

/// Openwall's vectors with bytes above 0x7F, which a sign-extension bug in
/// other implementations got wrong.
#[test]
fn reproduces_openwalls_high_byte_vectors() {
    assert_reproduces(&[
        Vector {
            password: b"\xa3",
            rounds: 5,
            salt: SALT_OK,
            hash: "$2b$05$/OK.fbVrR/bpIqNJ5ianF.Sa7shbm4.OzKpvFnX1pQLmQW96oUlCq",
        },
        Vector {
            password: b"\xff\xff\xa3",
            rounds: 5,
            salt: SALT_OK,
            hash: "$2b$05$/OK.fbVrR/bpIqNJ5ianF.CE5elHaaO4EbggVDjb8P19RukzXSM3e",
        },
        Vector {
            password: b"\xff\xa3345",
            rounds: 5,
            salt: SALT_OK,
            hash: "$2y$05$/OK.fbVrR/bpIqNJ5ianF.nRht2l/HRhr6zmCp9vYUvvsqynflf9e",
        },
        Vector {
            password: &[0xaa; 72],
            rounds: 5,
            salt: SALT_OK,
            hash: "$2a$05$/OK.fbVrR/bpIqNJ5ianF.swQOIzjOiJ9GHEPuhEkvqrUyvWhEMx6",
        },
    ]);
}

/// From jBCrypt's `TestBCrypt.java`.
#[test]
fn reproduces_jbcrypts_vectors() {
    assert_reproduces(&[
        Vector {
            password: b"",
            rounds: 6,
            salt: [
                0x14, 0x4b, 0x3d, 0x69, 0x1a, 0x7b, 0x4e, 0xcf, 0x39, 0xcf, 0x73, 0x5c, 0x7f, 0xa7,
                0xa7, 0x9c,
            ],
            hash: "$2a$06$DCq7YPn5Rq63x1Lad4cll.TV4S6ytwfsfvkgY8jIucDrjc8deX1s.",
        },
        Vector {
            password: b"a",
            rounds: 6,
            salt: [
                0xa3, 0x61, 0x2d, 0x8c, 0x9a, 0x37, 0xda, 0xc2, 0xf9, 0x9d, 0x94, 0xda, 0x03, 0xbd,
                0x45, 0x21,
            ],
            hash: "$2a$06$m0CrhHm10qJ3lXRY.5zDGO3rS2KdeeWLuGmsfGlMfOxih58VYVfxe",
        },
        Vector {
            password: b"abc",
            rounds: 6,
            salt: [
                0x2a, 0x1f, 0x1d, 0xc7, 0x0a, 0x3d, 0x14, 0x79, 0x56, 0xa4, 0x6f, 0xeb, 0xe3, 0x01,
                0x60, 0x17,
            ],
            hash: "$2a$06$If6bvum7DFjUnE9p2uDeDu0YHzrHM6tf.iqN8.yx.jNN1ILEf7h0i",
        },
        Vector {
            password: b"abcdefghijklmnopqrstuvwxyz",
            rounds: 6,
            salt: [
                0x02, 0xd1, 0x17, 0x6d, 0x74, 0x15, 0x8e, 0xe2, 0x9c, 0xff, 0xda, 0xc6, 0x15, 0x0c,
                0xf1, 0x23,
            ],
            hash: "$2a$06$.rCVZVOThsIa97pEDOxvGuRRgzG64bvtJ0938xuqzv18d3ZpQhstC",
        },
        Vector {
            password: b"~!@#$%^&*()      ~!@#$%^&*()PNBFRD",
            rounds: 6,
            salt: [
                0x85, 0x12, 0xae, 0x0d, 0x0f, 0xac, 0x4e, 0xc9, 0xa5, 0x97, 0x8f, 0x79, 0xb6, 0x17,
                0x10, 0x28,
            ],
            hash: "$2a$06$fPIsBO8qRqkjj273rfaOI.HtSV9jLDpTbZn782DC6/t7qT67P6FfO",
        },
    ]);
}

/// From jBCrypt too, at the Tool's default cost. Each step of cost doubles a
/// test's time, and cargo-mutants reruns the tests for every mutant, so only
/// this one runs that high, and only once.
#[test]
fn reproduces_a_vector_at_the_default_cost() {
    let salt = [
        0x9b, 0x7c, 0x9d, 0x2a, 0xda, 0x0f, 0xd0, 0x70, 0x91, 0xc9, 0x15, 0xd1, 0x51, 0x77, 0x01,
        0xd6,
    ];

    assert_eq!(
        hash_password(b"", Cost::new(10).unwrap(), &salt),
        "$2b$10$k1wbIrmNyFAPwPVPSVa/zecw2BCEnBwVS2GbrmgzxFUOqW9dk4TCW",
    );
}

/// Made once with Apache's `htpasswd -nbBC 4` (2.4, macOS).
#[test]
fn reproduces_htpasswds_hashes() {
    assert_reproduces(&[
        Vector {
            password: b"password",
            rounds: 4,
            salt: [
                0x09, 0x75, 0xe8, 0xf0, 0xb0, 0x9a, 0xde, 0x09, 0x99, 0xa3, 0x78, 0x26, 0x5b, 0x9f,
                0xb9, 0x73,
            ],
            hash: "$2y$04$AVVm6JAY1ekXm1ekU383aupjO.FzsKAO6mQJ.x7od2159k2XiNBPW",
        },
        Vector {
            password: "pässwörd 🔐 ไทย".as_bytes(),
            rounds: 4,
            salt: [
                0x17, 0x82, 0xe0, 0x8f, 0xe3, 0xde, 0x0b, 0x3f, 0xbc, 0xbb, 0x55, 0x36, 0x99, 0x77,
                0x7a, 0x86,
            ],
            hash: "$2y$04$D2Jeh8NcAx86szS0kVb4feBcK6lQFzMIH/UiTG42huJ3QtzFNu4QC",
        },
        Vector {
            password: b"",
            rounds: 4,
            salt: [
                0x5a, 0xce, 0xc1, 0xfc, 0x88, 0x28, 0xd8, 0xe8, 0x80, 0x41, 0xdb, 0xe3, 0x44, 0xab,
                0x96, 0x47,
            ],
            hash: "$2y$04$Uq5/9Gem0Mg.ObthPIsUPuFzp4o9kVsYQvSqk7T/ImU64BbPVuOpW",
        },
    ]);
}

/// `crypt_blowfish` gives `$2a$` a safety tweak that changes this one hash.
/// This crate reads `$2a$` as `$2b$`, so it matches no password here.
#[test]
fn does_not_copy_openwalls_2a_safety_tweak() {
    assert!(!verify_password(
        b"\xff\xff\xa3",
        "$2a$05$/OK.fbVrR/bpIqNJ5ianF.nqd1wy.pTMdcvrRWxyiGL2eMz.2a85.",
    ));
}
