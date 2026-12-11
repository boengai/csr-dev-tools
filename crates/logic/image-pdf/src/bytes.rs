//! Numbers read out of a file's bytes, which a short file does not have.

/// The big-endian `u16` at `at`.
pub(crate) fn be16(bytes: &[u8], at: usize) -> Option<u16> {
    let end = at.checked_add(2)?;
    Some(u16::from_be_bytes(bytes.get(at..end)?.try_into().ok()?))
}

/// The big-endian `u32` at `at`.
pub(crate) fn be32(bytes: &[u8], at: usize) -> Option<u32> {
    let end = at.checked_add(4)?;
    Some(u32::from_be_bytes(bytes.get(at..end)?.try_into().ok()?))
}

/// Whether `bytes` holds `text` at `at`.
pub(crate) fn has(bytes: &[u8], at: usize, text: &[u8]) -> bool {
    at.checked_add(text.len())
        .and_then(|end| bytes.get(at..end))
        .is_some_and(|found| found == text)
}

#[cfg(test)]
mod tests;
