//! The static host's limit on one file (`docs/quality/gates.md` → "Byte
//! ceilings" → "The per-file limit"). Cloudflare Pages takes no file over
//! 25 MiB. It counts the file as uploaded, so this judges raw bytes, not brotli.

use serde_json::Value;

use crate::Finding;
use crate::bytes::{byte_counts, parse_json};

const PAGES_FILE_LIMIT: u64 = 25 * 1024 * 1024;

/// Each file over the limit, from what `measure-bytes.mjs` read from a build:
/// `raw` holds each file's size. It must name every file of `files`, so that a
/// measurement without the sizes cannot pass.
pub fn over_limit(measured: &str) -> Result<Vec<Finding>, String> {
    let value = parse_json(measured)?;
    let object = |name: &str| {
        value
            .get(name)
            .and_then(Value::as_object)
            .ok_or_else(|| format!("has no `{name}` object"))
    };
    let sizes = byte_counts(object("raw")?)?;
    if let Some(file) = object("files")?
        .keys()
        .find(|file| !sizes.contains_key(*file))
    {
        return Err(format!("has no raw size for {file}"));
    }
    Ok(sizes
        .into_iter()
        .filter(|&(_, bytes)| bytes > PAGES_FILE_LIMIT)
        .map(|(file, bytes)| {
            let message =
                format!("{bytes} B is over the static host's {PAGES_FILE_LIMIT} B per file");
            Finding::new("file-limit", file, 0, message)
        })
        .collect())
}
