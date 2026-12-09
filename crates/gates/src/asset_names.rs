//! The cache rule's safety check (`docs/quality/gates.md` → "Cache rule for
//! `/assets/*`"). The Dioxus build's `_headers` serves everything under
//! `/assets/` as immutable for a year, which is safe only while a file's name
//! changes with its bytes. So each file under `assets/` must carry a content
//! hash in its own name or in its folder's: dx's `-dxh<hex>` before the
//! extension, or the `-dxh<hex>` of a worker folder that `build-workers.ts`
//! names (ADR-0040 §2). A file with a fixed URL does not belong there: a
//! licence notice ships under `licenses/`, which no rule caches.

use crate::Finding;
use crate::bytes::Build;

/// The fewest hex digits of a hash. dx and the worker build write 16.
const MIN_HASH_DIGITS: usize = 8;

/// Whether a name ends in `-dxh<hex>`, the hash dx and the worker build write.
fn ends_in_hash(name: &str) -> bool {
    name.rsplit_once("-dxh").is_some_and(|(stem, hash)| {
        !stem.is_empty()
            && hash.len() >= MIN_HASH_DIGITS
            && hash.bytes().all(|byte| byte.is_ascii_hexdigit())
    })
}

/// Whether a file under `assets/` has a content hash: in its name, before the
/// extension, or in the name of any folder it is in.
fn is_hashed(under_assets: &str) -> bool {
    let mut parts = under_assets.split('/');
    let file = parts.next_back().unwrap_or_default();
    let stem = file.rsplit_once('.').map_or(file, |(stem, _)| stem);
    ends_in_hash(stem) || parts.any(ends_in_hash)
}

/// Each file under `assets/` with no content hash in its name or its folder's.
pub fn check_asset_names(build: &Build) -> Vec<Finding> {
    build
        .files
        .keys()
        .filter_map(|path| Some((path, path.strip_prefix("assets/")?)))
        .filter(|(_, under_assets)| !is_hashed(under_assets))
        .map(|(path, _)| {
            Finding::new(
                "asset-hash",
                path,
                0,
                "is under assets/, which is cached as immutable, but its name and its folder's \
                 hold no content hash (`-dxh<hex>`): a returning visitor would keep an old copy. \
                 Hash it, or move a file that must keep its URL out of assets/",
            )
        })
        .collect()
}
