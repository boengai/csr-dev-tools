//! The wire format of a key (RFC 4253 §6.6): strings, each led by its length as
//! four bytes, as `main`'s `parseKeyBlob` reads them, and the size it makes of them.

use logic_base64_codec::text_of;

/// `main`'s `SshKeyBlobReader`: a cursor that fails, not panics, past the end.
struct Reader<'a> {
    data: &'a [u8],
    at: usize,
}

impl<'a> Reader<'a> {
    /// The next `count` bytes, or nothing if fewer are left.
    fn take(&mut self, count: usize) -> Option<&'a [u8]> {
        let end = self.at.checked_add(count)?;
        let taken = self.data.get(self.at..end)?;
        self.at = end;
        Some(taken)
    }

    /// A string: four bytes of length, then that many bytes.
    fn bytes(&mut self) -> Option<&'a [u8]> {
        let length = u32::from_be_bytes(self.take(4)?.try_into().ok()?);
        self.take(usize::try_from(length).ok()?)
    }

    /// A string as `TextDecoder` reads it.
    fn text(&mut self) -> Option<String> {
        self.bytes().map(text_of)
    }
}

/// The bits of a big-endian integer, leading zero bytes not counted; none for no bits.
fn bit_length(number: &[u8]) -> usize {
    let start = number.iter().take_while(|byte| **byte == 0).count();
    number.get(start).map_or(0, |high| {
        (number.len() - start - 1) * 8 + 8 - high.leading_zeros() as usize
    })
}

/// The size `main` shows of a curve, 256 for a name it does not know.
fn curve_bits(name: &str) -> usize {
    match name {
        "nistp384" => 384,
        "nistp521" => 521,
        _ => 256,
    }
}

/// The size of the key in `blob`, whose line said it is of `expected` type, or
/// nothing if the blob is cut short or says another type.
pub(crate) fn bits(blob: &[u8], expected: &str) -> Option<usize> {
    let mut reader = Reader { data: blob, at: 0 };
    if reader.text()? != expected {
        return None;
    }
    match expected {
        "ssh-rsa" => {
            reader.bytes()?;
            Some(bit_length(reader.bytes()?))
        }
        "ssh-ed25519" | "sk-ssh-ed25519@openssh.com" => Some(256),
        "ssh-dss" => Some(bit_length(reader.bytes()?)),
        _ => Some(curve_bits(&reader.text()?)),
    }
}
