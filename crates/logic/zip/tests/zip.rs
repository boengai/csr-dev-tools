//! The tests of `logic-zip`, one binary: the archive it writes, its time maths,
//! and its output against jszip's.

#[cfg(test)]
#[path = "zip/archive.rs"]
mod archive;
#[cfg(test)]
#[path = "zip/jszip.rs"]
mod jszip;
#[cfg(test)]
#[path = "zip/reader.rs"]
mod reader;
#[cfg(test)]
#[path = "zip/refusals.rs"]
mod refusals;
#[cfg(test)]
#[path = "zip/time.rs"]
mod time;
