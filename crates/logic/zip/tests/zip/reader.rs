//! A strict reader of ZIP bytes that does not use the `zip` crate, so a test
//! can say what the archive holds without trusting the writer's own reader. It
//! accepts only the plain layout a store-mode archive has: no ZIP64, no data
//! descriptor, no archive comment, and no byte that is not in a local entry, the
//! central directory or the end record.

const LOCAL: u32 = 0x0403_4b50;
const CENTRAL: u32 = 0x0201_4b50;
const END: u32 = 0x0605_4b50;
/// General-purpose flag bit 11: the name is UTF-8.
const UTF8_NAME: u16 = 0x0800;
const LOCAL_LEN: usize = 30;
const CENTRAL_LEN: usize = 46;
const END_LEN: usize = 22;

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Entry {
    pub(crate) name: String,
    /// The "made by" host, the high byte of "version made by": 0 is DOS. The
    /// version in the low byte is not read, since it differs from jszip's.
    pub(crate) host: u8,
    /// The general-purpose flags: only bit 11, a UTF-8 name, is allowed, and it
    /// is set exactly when the name is not ASCII.
    pub(crate) flags: u16,
    pub(crate) method: u16,
    /// The DOS date and the DOS time, as the 16-bit words they are written as.
    pub(crate) date: u16,
    pub(crate) time: u16,
    pub(crate) crc: u32,
    /// The external attributes: 0 for a file, and for a folder the DOS directory
    /// bit alone. A Unix mode in the high half would be applied by an extractor.
    pub(crate) external: u32,
    pub(crate) data: Vec<u8>,
}

impl Entry {
    pub(crate) fn is_folder(&self) -> bool {
        self.name.ends_with('/')
    }

    /// `(year, month, day)` and `(hour, minute, second)` of the DOS words.
    pub(crate) fn stamp(&self) -> ((u16, u16, u16), (u16, u16, u16)) {
        (
            (
                1980 + (self.date >> 9),
                (self.date >> 5) & 0xf,
                self.date & 0x1f,
            ),
            (
                self.time >> 11,
                (self.time >> 5) & 0x3f,
                (self.time & 0x1f) * 2,
            ),
        )
    }
}

fn u16_at(bytes: &[u8], at: usize) -> Result<u16, String> {
    let two = bytes.get(at..at + 2).ok_or("read past the end")?;
    Ok(u16::from_le_bytes([two[0], two[1]]))
}

fn u32_at(bytes: &[u8], at: usize) -> Result<u32, String> {
    let four = bytes.get(at..at + 4).ok_or("read past the end")?;
    Ok(u32::from_le_bytes([four[0], four[1], four[2], four[3]]))
}

pub(crate) fn crc32(data: &[u8]) -> u32 {
    let mut crc = !0_u32;
    for byte in data {
        crc ^= u32::from(*byte);
        for _ in 0..8 {
            crc = if crc & 1 == 1 {
                (crc >> 1) ^ 0xedb8_8320
            } else {
                crc >> 1
            };
        }
    }
    !crc
}

/// Reads every entry in central-directory order, and fails on anything the
/// plain store layout would not have.
pub(crate) fn read(bytes: &[u8]) -> Result<Vec<Entry>, String> {
    let end = bytes
        .len()
        .checked_sub(END_LEN)
        .ok_or("shorter than an end record")?;
    if u32_at(bytes, end)? != END {
        return Err("no end record where the last 22 bytes should be one".into());
    }
    if u16_at(bytes, end + 4)? != 0 || u16_at(bytes, end + 6)? != 0 {
        return Err("a multi-disk archive".into());
    }
    let count = usize::from(u16_at(bytes, end + 10)?);
    if usize::from(u16_at(bytes, end + 8)?) != count {
        return Err("entry counts disagree".into());
    }
    if u16_at(bytes, end + 20)? != 0 {
        return Err("an archive comment".into());
    }
    let central_size = u32_at(bytes, end + 12)? as usize;
    let central_start = u32_at(bytes, end + 16)? as usize;
    if central_start + central_size != end {
        return Err("the central directory does not end where the end record starts".into());
    }

    let mut entries = Vec::with_capacity(count);
    let mut central = central_start;
    let mut next_local = 0;
    for _ in 0..count {
        let (entry, after_central, after_local) = entry_at(bytes, central, next_local)?;
        entries.push(entry);
        central = after_central;
        next_local = after_local;
    }
    if next_local != central_start {
        return Err("bytes between the last entry and the central directory".into());
    }
    if central != end {
        return Err("bytes between the central directory and the end record".into());
    }
    Ok(entries)
}

/// The entry whose central header is at `central`, and where the next central
/// header and the next local one must start. Its local header must start at
/// `local`, so the entries lie end to end.
fn entry_at(bytes: &[u8], central: usize, local: usize) -> Result<(Entry, usize, usize), String> {
    if u32_at(bytes, central)? != CENTRAL {
        return Err("not a central directory header".into());
    }
    let host = bytes.get(central + 5).copied().ok_or("read past the end")?;
    let flags = u16_at(bytes, central + 8)?;
    let method = u16_at(bytes, central + 10)?;
    let time = u16_at(bytes, central + 12)?;
    let date = u16_at(bytes, central + 14)?;
    let crc = u32_at(bytes, central + 16)?;
    let compressed = u32_at(bytes, central + 20)? as usize;
    let size = u32_at(bytes, central + 24)? as usize;
    let name_len = usize::from(u16_at(bytes, central + 28)?);
    let extra_len = usize::from(u16_at(bytes, central + 30)?);
    let comment_len = usize::from(u16_at(bytes, central + 32)?);
    let external = u32_at(bytes, central + 38)?;
    let local_at = u32_at(bytes, central + 42)? as usize;
    let name = bytes
        .get(central + CENTRAL_LEN..central + CENTRAL_LEN + name_len)
        .ok_or("name past the end")?;
    let name = String::from_utf8(name.to_vec()).map_err(|_| "a name that is not UTF-8")?;
    let after_central = central + CENTRAL_LEN + name_len + extra_len + comment_len;

    if flags & 0x8 != 0 {
        return Err(format!("{name}: sizes in a data descriptor"));
    }
    if flags != if name.is_ascii() { 0 } else { UTF8_NAME } {
        return Err(format!(
            "{name}: flags {flags:#06x}, not the UTF-8 name flag exactly when the name needs it"
        ));
    }
    if compressed == 0xffff_ffff || size == 0xffff_ffff || local_at == 0xffff_ffff {
        return Err(format!("{name}: a ZIP64 marker"));
    }
    if local_at != local {
        return Err(format!("{name}: local header at {local_at}, not {local}"));
    }
    if u32_at(bytes, local)? != LOCAL {
        return Err(format!("{name}: not a local header"));
    }
    // The local header's flags through its name length (bytes 6 to 28) are the
    // central one's (bytes 8 to 30): flags, method, time, date, CRC-32, both sizes.
    let shared = bytes.get(local + 6..local + 28);
    if shared.is_none() || shared != bytes.get(central + 8..central + 30) {
        return Err(format!(
            "{name}: the local header and the central one disagree"
        ));
    }
    if bytes.get(local + LOCAL_LEN..local + LOCAL_LEN + name_len) != Some(name.as_bytes()) {
        return Err(format!("{name}: the local header names another file"));
    }
    let local_extra = usize::from(u16_at(bytes, local + 28)?);
    let start = local + LOCAL_LEN + name_len + local_extra;
    let data = bytes
        .get(start..start + compressed)
        .ok_or("data past the end")?
        .to_vec();
    if method == 0 && compressed != size {
        return Err(format!(
            "{name}: stored, but {compressed} bytes hold {size}"
        ));
    }
    if method == 0 && crc32(&data) != crc {
        return Err(format!("{name}: the CRC-32 is not the data's"));
    }
    Ok((
        Entry {
            name,
            host,
            flags,
            method,
            date,
            time,
            crc,
            external,
            data,
        },
        after_central,
        start + compressed,
    ))
}
