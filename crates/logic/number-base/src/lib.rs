//! Conversion of whole numbers up to `u128::MAX` between bases 2 to 36, and
//! the four boxes of the Number Base Converter that use it.

mod fields;

pub use fields::{Field, Fields, Job};

const DIGITS: &[u8; 36] = b"0123456789abcdefghijklmnopqrstuvwxyz";

/// Converts a number string from one base to another (bases 2-36). Returns
/// lowercase, or why the input is refused.
pub fn convert_base(value: &str, from_base: u32, to_base: u32) -> Result<String, String> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err("Empty input".to_string());
    }
    if !(2..=36).contains(&from_base) {
        return Err(format!("Invalid fromBase: {from_base}. Must be 2-36."));
    }
    if !(2..=36).contains(&to_base) {
        return Err(format!("Invalid toBase: {to_base}. Must be 2-36."));
    }

    let lower = trimmed.to_ascii_lowercase();

    // Parse input to u128
    let mut decimal: u128 = 0;
    for ch in lower.chars() {
        let digit_val = match ch {
            '0'..='9' => (ch as u32) - ('0' as u32),
            'a'..='z' => (ch as u32) - ('a' as u32) + 10,
            _ => {
                return Err(format!("Invalid character '{ch}' for base {from_base}"));
            }
        };
        if digit_val >= from_base {
            return Err(format!("Invalid character '{ch}' for base {from_base}"));
        }
        decimal = decimal
            .checked_mul(u128::from(from_base))
            .and_then(|d| d.checked_add(u128::from(digit_val)))
            .ok_or_else(|| "Number too large".to_string())?;
    }

    // Convert to target base
    let to_base = u128::from(to_base);
    let mut result = Vec::new();
    let mut remaining = decimal;
    // No u128 has more than 128 digits, its length in base 2. The bound lets
    // the loop end even when mutation testing breaks the division.
    for _ in 0..u128::BITS {
        let digit = (remaining % to_base) as usize;
        result.push(DIGITS[digit] as char);
        remaining /= to_base;
        if remaining == 0 {
            break;
        }
    }

    result.reverse();
    Ok(result.into_iter().collect())
}

/// Check if a string is valid for a given base.
pub fn is_valid_for_base(value: &str, base: u32) -> bool {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return true;
    }
    let lower = trimmed.to_ascii_lowercase();
    lower.chars().all(|ch| {
        let digit_val = match ch {
            '0'..='9' => (ch as u32) - ('0' as u32),
            'a'..='z' => (ch as u32) - ('a' as u32) + 10,
            _ => return false,
        };
        digit_val < base
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    // u128::MAX, and one more, in the bases the limit tests use.
    const MAX_DECIMAL: &str = "340282366920938463463374607431768211455";
    const MAX_BASE_36: &str = "f5lxx1zz5pnorynqglhzmsp33";
    const OVER_MAX_DECIMAL: &str = "340282366920938463463374607431768211456";
    const OVER_MAX_BASE_36: &str = "f5lxx1zz5pnorynqglhzmsp34";

    fn converted(value: &str, from_base: u32, to_base: u32) -> String {
        convert_base(value, from_base, to_base).unwrap()
    }

    fn refusal(value: &str, from_base: u32, to_base: u32) -> String {
        convert_base(value, from_base, to_base).unwrap_err()
    }

    #[test]
    fn decimal_to_binary() {
        assert_eq!(converted("42", 10, 2), "101010");
    }

    #[test]
    fn binary_to_decimal() {
        assert_eq!(converted("101010", 2, 10), "42");
    }

    #[test]
    fn decimal_to_hex() {
        assert_eq!(converted("255", 10, 16), "ff");
    }

    #[test]
    fn hex_to_decimal() {
        assert_eq!(converted("ff", 16, 10), "255");
    }

    #[test]
    fn decimal_to_octal() {
        assert_eq!(converted("8", 10, 8), "10");
    }

    #[test]
    fn octal_to_decimal() {
        assert_eq!(converted("10", 8, 10), "8");
    }

    #[test]
    fn zero_handling() {
        assert_eq!(converted("0", 10, 2), "0");
        assert_eq!(converted("0", 2, 16), "0");
        assert_eq!(converted("000", 36, 36), "0");
    }

    #[test]
    fn leading_zeros_are_dropped() {
        assert_eq!(converted("00ff", 16, 16), "ff");
    }

    #[test]
    fn large_number_roundtrip() {
        // 2^53 + 1, the first integer a JavaScript number cannot hold.
        let hex = converted("9007199254740993", 10, 16);
        assert_eq!(hex, "20000000000001");
        assert_eq!(converted(&hex, 16, 10), "9007199254740993");
    }

    #[test]
    fn every_digit_reads_and_writes_in_base_36() {
        assert_eq!(
            converted("zyxwvutsrqponmlkji", 36, 36),
            "zyxwvutsrqponmlkji"
        );
        assert_eq!(
            converted("hgfedcba9876543210", 36, 36),
            "hgfedcba9876543210"
        );
        assert_eq!(
            converted("zyxwvutsrqponm", 36, 10),
            "6135929200412191158034"
        );
        assert_eq!(
            converted("zyxwvutsrqponm", 36, 7),
            "44012353666455442032624010"
        );
    }

    #[test]
    fn input_case_is_ignored_and_output_is_lowercase() {
        assert_eq!(converted("FfZ", 36, 36), "ffz");
        assert_eq!(converted("FF", 16, 16), "ff");
    }

    #[test]
    fn surrounding_whitespace_is_trimmed() {
        // U+00A0 and U+3000 are whitespace to `str::trim` too.
        assert_eq!(converted(" \t42\r\n", 10, 2), "101010");
        assert_eq!(converted("\u{a0}42\u{3000}", 10, 10), "42");
    }

    #[test]
    fn the_largest_u128_converts() {
        assert_eq!(converted(MAX_DECIMAL, 10, 16), "f".repeat(32));
        assert_eq!(converted(MAX_DECIMAL, 10, 36), MAX_BASE_36);
        assert_eq!(converted(MAX_BASE_36, 36, 10), MAX_DECIMAL);
        // 128 digits, the longest output there is.
        assert_eq!(converted(MAX_DECIMAL, 10, 2), "1".repeat(128));
    }

    #[test]
    fn past_the_largest_u128_is_too_large() {
        // The last digit overflows the addition here,
        assert_eq!(refusal(OVER_MAX_DECIMAL, 10, 2), "Number too large");
        assert_eq!(refusal(OVER_MAX_BASE_36, 36, 2), "Number too large");
        // and the multiplication here.
        assert_eq!(refusal(&"1".repeat(129), 2, 10), "Number too large");
    }

    #[test]
    fn empty_input_error() {
        assert_eq!(refusal("", 10, 2), "Empty input");
        assert_eq!(refusal(" \n\t ", 10, 2), "Empty input");
    }

    #[test]
    fn invalid_char_for_base() {
        assert_eq!(refusal("2", 2, 10), "Invalid character '2' for base 2");
        assert_eq!(refusal("g", 16, 10), "Invalid character 'g' for base 16");
        assert_eq!(refusal("12a", 10, 2), "Invalid character 'a' for base 10");
    }

    #[test]
    fn characters_that_are_no_digit_are_refused() {
        // The ASCII neighbours of 0-9 and a-z, signs, separators, inner
        // whitespace and non-ASCII digits and letters.
        for ch in [
            '/', ':', '`', '{', '-', '+', '.', '_', ' ', '٣', 'é', 'É', '😀',
        ] {
            assert_eq!(
                refusal(&format!("1{ch}1"), 36, 10),
                format!("Invalid character '{ch}' for base 36")
            );
        }
    }

    #[test]
    fn the_refused_character_is_reported_in_lowercase() {
        assert_eq!(refusal("G", 16, 10), "Invalid character 'g' for base 16");
    }

    #[test]
    fn the_first_problem_in_the_input_wins() {
        let too_long_then_bad = format!("{}!", "9".repeat(40));
        assert_eq!(refusal(&too_long_then_bad, 10, 2), "Number too large");
        let bad_then_too_long = format!("!{}", "9".repeat(40));
        assert_eq!(
            refusal(&bad_then_too_long, 10, 2),
            "Invalid character '!' for base 10"
        );
    }

    #[test]
    fn bases_2_and_36_are_the_limits() {
        assert_eq!(converted("1", 2, 36), "1");
        assert_eq!(converted("z", 36, 2), "100011");
        for base in [0, 1, 37, u32::MAX] {
            assert_eq!(
                refusal("1", base, 10),
                format!("Invalid fromBase: {base}. Must be 2-36.")
            );
            assert_eq!(
                refusal("1", 10, base),
                format!("Invalid toBase: {base}. Must be 2-36.")
            );
        }
    }

    #[test]
    fn checks_run_in_order() {
        assert_eq!(refusal(" ", 1, 1), "Empty input");
        assert_eq!(refusal("!", 1, 37), "Invalid fromBase: 1. Must be 2-36.");
        assert_eq!(refusal("!", 10, 37), "Invalid toBase: 37. Must be 2-36.");
    }

    #[test]
    fn is_valid_binary() {
        assert!(is_valid_for_base("0101", 2));
        assert!(!is_valid_for_base("0123", 2));
    }

    #[test]
    fn is_valid_hex() {
        assert!(is_valid_for_base("ff00", 16));
        assert!(is_valid_for_base("FF00", 16));
        assert!(!is_valid_for_base("zz", 16));
    }

    #[test]
    fn is_valid_empty() {
        assert!(is_valid_for_base("", 10));
        assert!(is_valid_for_base(" \t\n", 10));
    }

    #[test]
    fn is_valid_stops_below_the_base() {
        assert!(is_valid_for_base("9", 10));
        assert!(!is_valid_for_base("a", 10));
        assert!(is_valid_for_base("a", 11));
        assert!(is_valid_for_base("z", 36));
        assert!(!is_valid_for_base("z", 35));
    }

    #[test]
    fn is_valid_trims_but_refuses_other_characters() {
        assert!(is_valid_for_base(" \u{a0}42\n", 10));
        for value in ["4 2", "-1", "+1", "1.5", "1_000", "/", ":", "`", "{", "é"] {
            assert!(!is_valid_for_base(value, 36), "{value:?}");
        }
    }

    // Kept from before the split: this does not check that the base is 2 to 36,
    // and it does not parse the number, so no length is too long.
    #[test]
    fn is_valid_checks_neither_the_base_range_nor_the_size() {
        assert!(!is_valid_for_base("0", 0));
        assert!(is_valid_for_base("0", 1));
        assert!(!is_valid_for_base("1", 1));
        assert!(is_valid_for_base("z9", 37));
        assert!(is_valid_for_base("z9", u32::MAX));
        assert!(!is_valid_for_base("!", u32::MAX));
        assert!(is_valid_for_base(&"9".repeat(40), 10));
    }
}
