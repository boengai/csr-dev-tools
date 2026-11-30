//! Integer truncation that the wire format and the schema parser rely on.

/// The low 32 bits of `value`, as `value as u32` keeps them.
pub(crate) fn low_u32(value: u64) -> u32 {
    let [a, b, c, d, ..] = value.to_le_bytes();
    u32::from_le_bytes([a, b, c, d])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_only_the_low_32_bits() {
        assert_eq!(low_u32(0x0102_0304_0506_0708), 0x0506_0708);
        assert_eq!(low_u32(u64::from(u32::MAX)), u32::MAX);
        assert_eq!(low_u32(1 << 32), 0);
    }
}
