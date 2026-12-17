//! The Protocol Buffers wire format: varints, tags and fixed-width values.

use crate::bits::low_u32;

pub(super) const WIRE_VARINT: u32 = 0;
pub(super) const WIRE_64BIT: u32 = 1;
pub(super) const WIRE_LENGTH_DELIMITED: u32 = 2;
pub(super) const WIRE_32BIT: u32 = 5;

// ── Encoding ──

pub(super) fn encode_varint(value: u64, buf: &mut Vec<u8>) {
    for shift in (0..u64::BITS).step_by(7) {
        let rest = value >> shift;
        let [low, ..] = rest.to_le_bytes();
        if rest < 0x80 {
            buf.push(low);
            break;
        }
        buf.push(low | 0x80);
    }
}

pub(super) fn encode_tag(field_number: u32, wire_type: u32, buf: &mut Vec<u8>) {
    encode_varint(u64::from(field_number) * 8 + u64::from(wire_type), buf);
}

pub(super) fn encode_zigzag32(n: i32) -> u64 {
    u64::from(((n << 1) ^ (n >> 31)).cast_unsigned())
}

pub(super) fn encode_zigzag64(n: i64) -> u64 {
    ((n << 1) ^ (n >> 63)).cast_unsigned()
}

// ── Decoding ──

pub(super) struct WireReader<'a> {
    rest: &'a [u8],
}

impl<'a> WireReader<'a> {
    pub(super) fn new(rest: &'a [u8]) -> Self {
        Self { rest }
    }

    pub(super) fn is_empty(&self) -> bool {
        self.rest.is_empty()
    }

    /// Bits above the 64th are dropped.
    pub(super) fn read_varint(&mut self) -> Result<u64, String> {
        let mut result: u64 = 0;
        for shift in (0..u64::BITS).step_by(7) {
            let [byte] = self.take("varint")?;
            result += u64::from(byte & 0x7F) << shift;
            if byte < 0x80 {
                return Ok(result);
            }
        }
        Err("Varint too long".into())
    }

    /// The field number and the wire type.
    pub(super) fn read_tag(&mut self) -> Result<(u32, u32), String> {
        let tag = self.read_varint()?;
        Ok((low_u32(tag >> 3), low_u32(tag & 0x7)))
    }

    /// A length, cut to its low 32 bits as on `wasm32`, then that many bytes.
    pub(super) fn read_bytes(&mut self) -> Result<&'a [u8], String> {
        let length = low_u32(self.read_varint()?) as usize;
        let (data, rest) = self
            .rest
            .split_at_checked(length)
            .ok_or_else(|| end_of_buffer("bytes"))?;
        self.rest = rest;
        Ok(data)
    }

    fn take<const N: usize>(&mut self, what: &str) -> Result<[u8; N], String> {
        let (taken, rest) = self
            .rest
            .split_first_chunk()
            .ok_or_else(|| end_of_buffer(what))?;
        self.rest = rest;
        Ok(*taken)
    }

    pub(super) fn read_fixed32(&mut self) -> Result<u32, String> {
        self.take("fixed32").map(u32::from_le_bytes)
    }

    pub(super) fn read_fixed64(&mut self) -> Result<u64, String> {
        self.take("fixed64").map(u64::from_le_bytes)
    }

    pub(super) fn skip_field(&mut self, wire_type: u32) -> Result<(), String> {
        match wire_type {
            WIRE_VARINT => {
                self.read_varint()?;
            }
            WIRE_64BIT => {
                self.read_fixed64()?;
            }
            WIRE_LENGTH_DELIMITED => {
                self.read_bytes()?;
            }
            WIRE_32BIT => {
                self.read_fixed32()?;
            }
            _ => return Err(format!("Unknown wire type {wire_type}")),
        }
        Ok(())
    }
}

fn end_of_buffer(what: &str) -> String {
    format!("Unexpected end of buffer reading {what}")
}

pub(super) fn decode_zigzag32(n: u32) -> i32 {
    (n >> 1).cast_signed() ^ -(n & 1).cast_signed()
}

pub(super) fn decode_zigzag64(n: u64) -> i64 {
    (n >> 1).cast_signed() ^ -(n & 1).cast_signed()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn varint(value: u64) -> Vec<u8> {
        let mut buf = Vec::new();
        encode_varint(value, &mut buf);
        buf
    }

    #[test]
    fn writes_and_reads_varints() {
        let cases: [(u64, &[u8]); 8] = [
            (0, &[0]),
            (1, &[1]),
            (127, &[127]),
            (128, &[0x80, 1]),
            (300, &[0xAC, 2]),
            (16_384, &[0x80, 0x80, 1]),
            (
                1 << 62,
                &[0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x40],
            ),
            (u64::MAX, &[255, 255, 255, 255, 255, 255, 255, 255, 255, 1]),
        ];
        for (value, bytes) in cases {
            assert_eq!(varint(value), bytes, "{value}");
            let mut reader = WireReader::new(bytes);
            assert_eq!(reader.read_varint(), Ok(value), "{value}");
            assert!(reader.is_empty());
        }
    }

    #[test]
    fn stops_a_varint_at_ten_bytes_or_the_end() {
        assert_eq!(
            WireReader::new(&[0x80]).read_varint(),
            Err("Unexpected end of buffer reading varint".into())
        );
        assert_eq!(
            WireReader::new(&[0x80; 11]).read_varint(),
            Err("Varint too long".into())
        );
    }

    #[test]
    fn reads_tags_lengths_and_fixed_widths_in_turn() {
        let bytes = [0x0A, 2, 7, 8, 1, 2, 3, 4, 8, 7, 6, 5, 4, 3, 2, 1, 9];
        let mut reader = WireReader::new(&bytes);
        assert_eq!(reader.read_tag(), Ok((1, 2)));
        assert_eq!(reader.read_bytes(), Ok(&[7, 8][..]));
        assert_eq!(reader.read_fixed32(), Ok(0x0403_0201));
        assert_eq!(reader.read_fixed64(), Ok(0x0102_0304_0506_0708));
        assert!(!reader.is_empty());
        assert_eq!(
            reader.read_fixed32(),
            Err("Unexpected end of buffer reading fixed32".into())
        );
        assert_eq!(
            reader.read_fixed64(),
            Err("Unexpected end of buffer reading fixed64".into())
        );
    }

    #[test]
    fn writes_tags() {
        let mut buf = Vec::new();
        encode_tag(1, WIRE_LENGTH_DELIMITED, &mut buf);
        encode_tag(300, WIRE_32BIT, &mut buf);
        encode_tag(u32::MAX, WIRE_64BIT, &mut buf);
        assert_eq!(buf, [0x0A, 0xE5, 0x12, 0xF9, 255, 255, 255, 0x7F]);
    }

    #[test]
    fn zigzag_keeps_small_negative_numbers_small() {
        for (n, encoded) in [
            (0, 0),
            (-1, 1),
            (1, 2),
            (-2, 3),
            (i32::MAX, 0xFFFF_FFFE),
            (i32::MIN, u32::MAX),
        ] {
            assert_eq!(encode_zigzag32(n), u64::from(encoded));
            assert_eq!(decode_zigzag32(encoded), n);
        }
        for (n, encoded) in [
            (0, 0),
            (-1, 1),
            (1, 2),
            (-2, 3),
            (i64::MAX, u64::MAX - 1),
            (i64::MIN, u64::MAX),
        ] {
            assert_eq!(encode_zigzag64(n), encoded);
            assert_eq!(decode_zigzag64(encoded), n);
        }
    }
}
