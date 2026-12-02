//! How the result is written for the page: the thousands in the host count,
//! and the binary rows split into network and host bits.

/// `Number.prototype.toLocaleString()` for a whole number in `en-US`: groups
/// of three digits with commas. `main` uses the visitor's own locale; this is
/// the one the journey reads.
pub fn group_digits(number: u64) -> String {
    let digits = number.to_string();
    let mut grouped = String::with_capacity(digits.len() + digits.len() / 3);
    for (at, digit) in digits.chars().enumerate() {
        if at > 0 && (digits.len() - at).is_multiple_of(3) {
            grouped.push(',');
        }
        grouped.push(digit);
    }
    grouped
}

/// `formatBinarySegment` of `IpSubnetCalculator.tsx`: `bits` as they sit from
/// bit `start`, with a dot before each bit that opens a byte, other than the
/// very first.
fn segment(bits: &str, start: usize) -> String {
    let mut text = String::with_capacity(bits.len() + 4);
    for (at, bit) in bits.chars().enumerate() {
        let index = start + at;
        if index > 0 && index.is_multiple_of(8) {
            text.push('.');
        }
        text.push(bit);
    }
    text
}

/// A binary address cut after `prefix_length` bits: the network bits and the
/// host bits, each with the dots `main` writes in it. The host part of a cut
/// at a byte starts with a dot, and a part with no bits is empty.
pub fn split_binary(binary: &str, prefix_length: u8) -> (String, String) {
    let bits: String = binary.chars().filter(|&bit| bit != '.').collect();
    let cut = usize::from(prefix_length);
    // The bits are ASCII 0 and 1.
    let (network, host) = bits.split_at(cut.min(bits.len()));
    (segment(network, 0), segment(host, cut))
}

/// The screen-reader text after a binary row.
pub fn bits_note(prefix_length: u8) -> String {
    format!(
        " ({prefix_length} network bits in blue, {} host bits in yellow)",
        32_u8.saturating_sub(prefix_length)
    )
}
