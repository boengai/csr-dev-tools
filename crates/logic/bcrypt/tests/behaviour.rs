//! The cost range, and what `verify_password` accepts and refuses.

use logic_bcrypt::{Cost, hash_password, verify_password};

/// `password` hashed by Apache's `htpasswd` at cost 4.
const HASH: &str = "$2y$04$AVVm6JAY1ekXm1ekU383aupjO.FzsKAO6mQJ.x7od2159k2XiNBPW";
const SALT: [u8; 16] = [
    0x09, 0x75, 0xe8, 0xf0, 0xb0, 0x9a, 0xde, 0x09, 0x99, 0xa3, 0x78, 0x26, 0x5b, 0x9f, 0xb9, 0x73,
];

/// `HASH` with the byte at `at` set to `to`.
fn with_char(at: usize, to: u8) -> String {
    let mut bytes = HASH.as_bytes().to_vec();
    bytes[at] = to;
    String::from_utf8_lossy(&bytes).into_owned()
}

#[test]
fn takes_costs_4_to_31() {
    for rounds in [4, 5, 30, 31] {
        assert!(Cost::new(rounds).is_ok(), "{rounds}");
    }
    for rounds in [0, 3, 32, 68, u32::MAX] {
        assert_eq!(
            Cost::new(rounds).unwrap_err().to_string(),
            "Cost must be between 4 and 31",
        );
    }
}

#[test]
fn only_the_first_72_bytes_of_a_password_count() {
    let hash = |length: usize| hash_password(&vec![b'a'; length], Cost::new(4).unwrap(), &SALT);

    assert_ne!(hash(71), hash(72));
    assert_eq!(hash(72), hash(73));
    assert_eq!(hash(72), hash(200));
}

#[test]
fn accepts_versions_2a_2b_and_2y_only() {
    for version in *b"aby" {
        assert!(verify_password(b"password", &with_char(2, version)));
    }
    // `$2x$` names a buggy hash in `crypt_blowfish`.
    for version in *b"xczB`{" {
        assert!(!verify_password(b"password", &with_char(2, version)));
    }
}

#[test]
fn refuses_a_hash_with_any_one_character_changed() {
    for at in 0..HASH.len() {
        let to = if HASH.as_bytes()[at] == b'.' {
            b'/'
        } else {
            b'.'
        };
        assert!(
            !verify_password(b"password", &with_char(at, to)),
            "position {at}"
        );
    }
}

/// Both swaps differ from the real hash by the same bits twice, which a
/// comparison that `XORed` the differences together would cancel out.
#[test]
fn refuses_a_hash_with_two_neighbours_swapped() {
    let mut bytes = HASH.as_bytes().to_vec();
    bytes.swap(40, 41);

    assert!(!verify_password(
        b"password",
        &String::from_utf8(bytes).unwrap()
    ));
}

/// The 22nd salt character holds two bits of the salt. The hash is compared
/// with the salt written out again, so its other four bits must be zero.
#[test]
fn refuses_a_salt_whose_last_character_has_spare_bits_set() {
    assert_eq!(HASH.as_bytes()[28], b'u');

    assert!(!verify_password(b"password", &with_char(28, b'v')));
}

#[test]
fn refuses_a_salt_character_outside_the_alphabet() {
    for at in [7, 18, 28] {
        assert!(
            !verify_password(b"password", &with_char(at, b'!')),
            "position {at}"
        );
    }
}

#[test]
fn refuses_strings_that_are_not_60_bytes() {
    let longer = format!("{HASH}.");
    for hash in [
        "",
        "not-a-hash",
        "$2b$04$tooshort",
        HASH.split_at(59).0,
        &longer,
    ] {
        assert!(!verify_password(b"password", hash), "{hash}");
    }
}

/// `Cost` stops at 4 to 31, but the cost in a hash being checked is read
/// loosely, as it always has been.
#[test]
fn verifies_costs_below_4() {
    for hash in [
        "$2b$00$AVVm6JAY1ekXm1ekU383audmW3S7jGSDK484WMfRNXec.eZQBGetG",
        "$2b$01$AVVm6JAY1ekXm1ekU383aucIU5greY0u.t76A16ZNgMKgfM6WJnkm",
        "$2b$02$AVVm6JAY1ekXm1ekU383auBJAD/kLBYGiWne80Z/uwTp3o.sM.2vG",
        "$2b$03$AVVm6JAY1ekXm1ekU383auEo0OajPYvWkB6se.Prn3Nghuo4I9Fme",
    ] {
        assert!(verify_password(b"password", hash), "{hash}");
        assert!(!verify_password(b"Password", hash), "{hash}");
    }
}

#[test]
fn reads_a_cost_with_a_plus_sign() {
    assert!(verify_password(b"password", &HASH.replace("$04$", "$+4$")));
}

/// Only the low six bits of a cost count, so 68 runs as 4.
#[test]
fn reads_cost_68_as_cost_4() {
    assert!(verify_password(b"password", &HASH.replace("$04$", "$68$")));
}

#[test]
fn refuses_a_cost_that_is_not_a_number() {
    for cost in ["$4 $", "$-4$", "$ab$"] {
        assert!(
            !verify_password(b"password", &HASH.replace("$04$", cost)),
            "{cost}"
        );
    }
}

/// 60 bytes with a two-byte character across byte 6, where the cost ends, or
/// byte 29, where the salt ends. Slicing the `str` there trapped in wasm.
#[test]
fn refuses_a_character_that_straddles_a_field() {
    let across_cost = format!("$2b$0é{}", "a".repeat(53));
    let across_salt = format!("$2b$04${}é{}", "a".repeat(21), "a".repeat(30));
    for hash in [across_cost, across_salt] {
        assert_eq!(hash.len(), 60);
        assert!(!verify_password(b"password", &hash), "{hash}");
    }
}
