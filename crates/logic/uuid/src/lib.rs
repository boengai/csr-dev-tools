//! UUID version 4 (RFC 9562 §5.4) from random bytes the caller supplies. With
//! no source of randomness here, the input fixes the output (ADR-0035 §2).

const HEX: [u8; 16] = *b"0123456789abcdef";

/// Format 16 bytes as a UUID string.
fn format_uuid(bytes: &[u8; 16]) -> String {
    let mut uuid = String::with_capacity(36);
    for (i, &b) in bytes.iter().enumerate() {
        if i == 4 || i == 6 || i == 8 || i == 10 {
            uuid.push('-');
        }
        uuid.push(char::from(HEX[usize::from(b >> 4)]));
        uuid.push(char::from(HEX[usize::from(b & 0x0f)]));
    }
    uuid
}

/// Make a UUID v4 string from 16 random bytes.
/// Sets version nibble (4) and variant bits (10xx).
pub fn uuid_v4(mut bytes: [u8; 16]) -> String {
    // Each mask clears the bits the `+` then sets. With `|`, a mutant that swaps
    // in `^` would behave the same, and no test could catch it.

    // Set version 4: byte 6 = 0100xxxx
    bytes[6] = (bytes[6] & 0x0f) + 0x40;
    // Set variant 1: byte 8 = 10xxxxxx
    bytes[8] = (bytes[8] & 0x3f) + 0x80;

    format_uuid(&bytes)
}

/// The range a number of UUIDs is held to.
pub const COUNT: (u8, u8) = (1, 100);

/// How many UUIDs `count` asks for, as `main`'s `generateBulkUuids` holds it:
/// `Math.max(1, Math.min(100, Math.floor(count) || 1))`. A count that is not a
/// number is 1, and one past a float's range is as good as the last.
pub fn count(count: f64) -> usize {
    let whole = count.floor();
    if whole.is_nan() {
        return usize::from(COUNT.0);
    }
    let held = (COUNT.0..=COUNT.1).find(|n| f64::from(*n) >= whole);
    usize::from(held.unwrap_or(COUNT.1))
}

/// Make multiple UUID v4 strings, calling `random_bytes` once for each. Count is
/// clamped to 1-100.
pub fn uuid_v4_bulk(count: i32, mut random_bytes: impl FnMut() -> [u8; 16]) -> Vec<String> {
    (0..count.clamp(1, 100).unsigned_abs())
        .map(|_| uuid_v4(random_bytes()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Hands out `[1; 16]`, `[2; 16]` and so on, so each UUID in a bulk result
    /// shows which draw made it.
    fn counting_bytes() -> impl FnMut() -> [u8; 16] {
        let mut draw = 0;
        move || {
            draw += 1;
            [draw; 16]
        }
    }

    fn uuids_from_draws(draws: u8) -> Vec<String> {
        (1..=draws).map(|draw| uuid_v4([draw; 16])).collect()
    }

    // All zeros shows the bits that are set, all ones the bits that are kept.
    #[test]
    fn version_and_variant_on_zeros() {
        assert_eq!(uuid_v4([0x00; 16]), "00000000-0000-4000-8000-000000000000");
    }

    #[test]
    fn version_and_variant_on_ones() {
        assert_eq!(uuid_v4([0xff; 16]), "ffffffff-ffff-4fff-bfff-ffffffffffff");
    }

    // Each byte differs, so order and hyphen positions show.
    #[test]
    fn bytes_keep_their_order() {
        assert_eq!(
            uuid_v4([0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15]),
            "00010203-0405-4607-8809-0a0b0c0d0e0f"
        );
        assert_eq!(
            uuid_v4([
                0x10, 0x32, 0x54, 0x76, 0x98, 0xba, 0xdc, 0xfe, 0x5a, 0xb4, 0xc3, 0xd2, 0xe1, 0xf0,
                0xa5, 0x69
            ]),
            "10325476-98ba-4cfe-9ab4-c3d2e1f0a569"
        );
    }

    // `main`'s `uuid.spec.ts` › generateBulkUuids, for the numbers it holds a
    // count to: 1, 10, 100, 0, 150, -1, 5.7 and NaN.
    #[test]
    fn a_count_is_held_to_1_through_100() {
        for (asked, made) in [(1.0, 1), (10.0, 10), (100.0, 100), (0.0, 1), (150.0, 100)] {
            assert_eq!(count(asked), made, "count {asked}");
        }
        for asked in [-1.0, -0.0, f64::MIN, f64::NEG_INFINITY, 0.5, 0.99, 1.0] {
            assert_eq!(count(asked), 1, "count {asked}");
        }
        for asked in [100.0, 100.5, 101.0, 1e21, f64::MAX, f64::INFINITY] {
            assert_eq!(count(asked), 100, "count {asked}");
        }
    }

    #[test]
    fn a_fractional_count_is_floored() {
        assert_eq!(count(5.7), 5);
        assert_eq!(count(2.0), 2);
        assert_eq!(count(2.999), 2);
        assert_eq!(count(99.9), 99);
        assert_eq!(count(-0.5), 1);
    }

    #[test]
    fn a_count_that_is_not_a_number_is_1() {
        assert_eq!(count(f64::NAN), 1);
    }

    #[test]
    fn bulk_makes_one_uuid_per_draw() {
        assert_eq!(
            uuid_v4_bulk(2, counting_bytes()),
            [
                "01010101-0101-4101-8101-010101010101",
                "02020202-0202-4202-8202-020202020202",
            ]
        );
        assert_eq!(uuid_v4_bulk(1, counting_bytes()), uuids_from_draws(1));
        assert_eq!(uuid_v4_bulk(100, counting_bytes()), uuids_from_draws(100));
    }

    #[test]
    fn bulk_raises_a_count_below_1() {
        for count in [0, -1, i32::MIN] {
            assert_eq!(
                uuid_v4_bulk(count, counting_bytes()),
                uuids_from_draws(1),
                "count {count}"
            );
        }
    }

    #[test]
    fn bulk_lowers_a_count_above_100() {
        for count in [101, 150, i32::MAX] {
            assert_eq!(
                uuid_v4_bulk(count, counting_bytes()),
                uuids_from_draws(100),
                "count {count}"
            );
        }
    }
}
