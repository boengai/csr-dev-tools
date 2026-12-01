//! A store-mode ZIP archive of a list of files: what React's `buildZipBlob`
//! (`src/utils/zip.ts` on `main`) hands to jszip, replaced by the `zip` crate
//! (ADR-0033 §1).
//!
//! What "the same archive" means, entry by entry, against jszip's
//! `generateAsync({ type: 'blob' })` with its defaults:
//!
//! - **Names and order.** The entries are in the order given, with the names as
//!   given. Like jszip's `createFolders`, a folder entry (`icons/`) comes
//!   before the first file inside it, shallowest first, and only once.
//! - **Store mode.** Every entry, folders too, is method 0: no compression.
//!   The sizes and the CRC-32 are in the local header, never in a data
//!   descriptor. The `zip` crate writes ZIP64 records when the archive needs
//!   them, which is past 65,535 entries (folders count) or 4 GiB. A reader that
//!   knows ZIP64 opens it, which jszip's output at that size is not: it wraps
//!   the entry count. wasm32 cannot hold 4 GiB, so only the count can be reached.
//! - **Time.** jszip stamps each entry with `new Date()` and writes its UTC
//!   fields (not local time) as a DOS date and time: 2-second steps, with an odd
//!   second rounded down. Nothing here reads a clock, because
//!   `SystemTime::now` traps on `wasm32-unknown-unknown`. The caller says when,
//!   once, and every entry gets that time. [`ZipTime::from_unix_millis`] turns
//!   `Date.now()` into the same UTC fields jszip writes. The few seconds jszip's
//!   per-entry clock could differ by within one archive are not kept.
//! - **Host and attributes.** The "made by" host is DOS, as in jszip, so the
//!   bytes do not depend on the machine that writes them. The external
//!   attributes are jszip's too: 0 for a file, and the DOS directory bit for a
//!   folder. No Unix mode is set, so an extractor applies none.
//!
//! What differs, all of it invisible to a ZIP reader: the "version made by"
//! number, and the extra field jszip adds to a non-ASCII name (both write the
//! UTF-8 name flag). Two entries with one path are an error here, where a
//! jszip `files` object silently keeps the later one.

use std::collections::HashSet;
use std::fmt;
use std::io::{Cursor, Write};

use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, DateTime, System, ZipWriter};

/// The first and last years a DOS date can hold.
const FIRST_YEAR: i64 = 1980;
const LAST_YEAR: i64 = 2107;
const MILLIS_PER_DAY: i64 = 86_400_000;
/// The longest path, in bytes, that `zip_store` takes: Linux's `PATH_MAX`, the
/// longest path an operating system holds. Each folder entry holds its whole
/// path, so without a limit a deep path costs memory in proportion to its
/// depth squared.
const MAX_PATH_BYTES: usize = 4096;
/// The DOS directory attribute, which is all a folder's external attributes hold.
const DOS_DIRECTORY: u32 = 0x10;

/// Why a list of files could not be zipped.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ZipError {
    /// The date or time is not one a ZIP archive can hold: before 1980,
    /// after 2107, or not on the calendar.
    InvalidTime,
    /// A path that is empty, has an empty, `.` or `..` part, as in `/a`,
    /// `a//b`, `a/` or `a/../b`, or has a backslash. A ZIP path has none: its
    /// separator is `/`, and the `zip` crate and readers take a name that ends in
    /// `\` for a folder. A NUL byte is refused too: readers that stop a name at
    /// it would read two paths as one. A part that starts with a drive letter and
    /// a colon, as in `C:x`, is refused as the `zip` crate's own `enclosed_name`
    /// does, since a Windows extractor reads it as a drive. So is a path of more
    /// than 4,096 bytes. A folder is not given: it comes from the files inside
    /// it. Paths are compared as they are written, so `A.png` and `a.png` are two.
    InvalidPath(String),
    /// Two entries have this path.
    DuplicatePath(String),
    /// The archive could not be written, for the reason the `zip` crate gives,
    /// such as an entry too large for a ZIP without ZIP64.
    Write(String),
}

impl fmt::Display for ZipError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidTime => f.write_str("The time is outside what a ZIP archive can hold"),
            Self::InvalidPath(path) => write!(f, "{path:?} is not a path a ZIP archive can hold"),
            Self::DuplicatePath(path) => write!(f, "{path:?} is in the archive twice"),
            Self::Write(reason) => write!(f, "Could not write the ZIP archive: {reason}"),
        }
    }
}

impl std::error::Error for ZipError {}

/// The modification time every entry gets, in UTC.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ZipTime(DateTime);

impl ZipTime {
    /// A calendar date and a time, in UTC. The year is 1980 to 2107, the second is
    /// 0 to 59 as `Date`'s is, and an odd second is rounded down to the even one
    /// below it, which is all a DOS time holds.
    pub fn new(
        year: u16,
        month: u8,
        day: u8,
        hour: u8,
        minute: u8,
        second: u8,
    ) -> Result<Self, ZipError> {
        if !(0..60).contains(&second) {
            // The `zip` crate takes a leap second, 60, and rounds it to 58.
            return Err(ZipError::InvalidTime);
        }
        DateTime::from_date_and_time(year, month, day, hour, minute, second)
            .map(Self)
            .map_err(|_| ZipError::InvalidTime)
    }

    /// The UTC time of `millis` since the Unix epoch, as `Date.now()` counts
    /// them, with the UTC getters jszip reads. A time before 1980 or after 2107
    /// is held to the nearest one a ZIP can hold, so a wrong clock never
    /// fails a download.
    pub fn from_unix_millis(millis: i64) -> Self {
        let (year, month, day) = civil_from_days(millis.div_euclid(MILLIS_PER_DAY));
        if year < FIRST_YEAR {
            return Self(DateTime::default());
        }
        if year > LAST_YEAR {
            // 2107-12-31 23:59:58, the last time a DOS date and time holds.
            return Self(
                DateTime::from_date_and_time(2107, 12, 31, 23, 59, 58).unwrap_or_default(),
            );
        }
        let seconds = millis.rem_euclid(MILLIS_PER_DAY) / 1000;
        let (hour, minute, second) = (seconds / 3600, seconds % 3600 / 60, seconds % 60);
        Self(
            DateTime::from_date_and_time(
                narrow(year),
                narrow(month),
                narrow(day),
                narrow(hour),
                narrow(minute),
                narrow(second),
            )
            .unwrap_or_default(),
        )
    }

    /// The date part as `(year, month, day)`.
    pub fn date(self) -> (u16, u8, u8) {
        (self.0.year(), self.0.month(), self.0.day())
    }

    /// The time part as `(hour, minute, second)`; the second is even.
    pub fn time(self) -> (u8, u8, u8) {
        (self.0.hour(), self.0.minute(), self.0.second())
    }
}

/// A number the calendar maths has already put in range, in a smaller type.
/// Out of range it is 0, which the date check then refuses.
fn narrow<T: TryFrom<i64> + Default>(value: i64) -> T {
    T::try_from(value).unwrap_or_default()
}

/// The proleptic Gregorian `(year, month, day)` of a day count since 1970-01-01
/// (Howard Hinnant's `civil_from_days`).
fn civil_from_days(days: i64) -> (i64, i64, i64) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let day_of_era = z.rem_euclid(146_097);
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_from_march = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_from_march + 2) / 5 + 1;
    let month = if month_from_march < 10 {
        month_from_march + 3
    } else {
        month_from_march - 9
    };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    (year, month, day)
}

/// Zips `entries` into a store-mode archive: each is a path inside the
/// archive, with `/` between folders, and the file's bytes. See the crate docs
/// for how it matches jszip's.
pub fn zip_store<P, B>(entries: &[(P, B)], modified: ZipTime) -> Result<Vec<u8>, ZipError>
where
    P: AsRef<str>,
    B: AsRef<[u8]>,
{
    // The external attributes are jszip's DOS ones: none for a file, and the
    // directory bit for a folder. Left to the `zip` crate they would hold a Unix
    // mode (0o100644 for a file), which an extractor applies.
    let options = SimpleFileOptions::default()
        .compression_method(CompressionMethod::Stored)
        .system(System::Dos)
        .last_modified_time(modified.0);
    let file_options = options.external_attributes(0);
    let folder_options = options.external_attributes(DOS_DIRECTORY);
    let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
    let mut seen: HashSet<&str> = HashSet::with_capacity(entries.len());
    let mut folders: HashSet<&str> = HashSet::new();
    for (path, bytes) in entries {
        let path = path.as_ref();
        if !valid_path(path) {
            return Err(ZipError::InvalidPath(path.to_owned()));
        }
        if !seen.insert(path) {
            return Err(ZipError::DuplicatePath(path.to_owned()));
        }
        // Folders are written shallowest first, so one that is in has every folder
        // above it in too: only the ones below the deepest known are new. Looking
        // each up would hash every prefix of the path for every file in a deep folder.
        let parents: Vec<&str> = parent_folders(path).collect();
        let first_new = parents
            .iter()
            .rposition(|folder| folders.contains(folder))
            .map_or(0, |known| known + 1);
        for folder in &parents[first_new..] {
            folders.insert(folder);
            writer
                .add_directory(*folder, folder_options)
                .map_err(write_error)?;
        }
        writer.start_file(path, file_options).map_err(write_error)?;
        writer.write_all(bytes.as_ref()).map_err(write_error)?;
    }
    writer.finish().map(Cursor::into_inner).map_err(write_error)
}

fn write_error(error: impl fmt::Display) -> ZipError {
    ZipError::Write(error.to_string())
}

fn valid_path(path: &str) -> bool {
    path.len() <= MAX_PATH_BYTES
        && !path.contains(['\\', '\0'])
        && path
            .split('/')
            .all(|part| !part.is_empty() && part != "." && part != ".." && !has_drive_prefix(part))
}

/// `C:`, or `c:x`: a letter and a colon at the start of a part.
fn has_drive_prefix(part: &str) -> bool {
    matches!(part.as_bytes(), [letter, b':', ..] if letter.is_ascii_alphabetic())
}

/// The folders above a file, shallowest first, each with its trailing slash:
/// `a/b/c.txt` has `a/` and `a/b/`.
fn parent_folders(path: &str) -> impl Iterator<Item = &str> {
    path.match_indices('/')
        .map(|(slash, _)| path.get(..=slash).unwrap_or_default())
}
