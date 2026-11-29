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
