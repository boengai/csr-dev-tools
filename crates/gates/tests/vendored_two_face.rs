//! `two-face` is the patched copy in `wasm/vendor/two-face` (#1189). Cargo drops
//! a patch with only a warning once it resolves a newer release, which would
//! bring the syntaxes of all 199 languages back into the Typst worker without a
//! failure.

use std::fs;
use std::path::Path;

#[test]
fn the_only_two_face_in_the_lockfile_is_the_vendored_one() {
    let lock = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../Cargo.lock");
    let lock = fs::read_to_string(lock).unwrap();
    let lock: toml::Table = toml::from_str(&lock).unwrap();
    let sources: Vec<Option<&toml::Value>> = lock["package"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|package| package["name"].as_str() == Some("two-face"))
        .map(|package| package.get("source"))
        .collect();
    // A path crate has no `source`.
    assert_eq!(
        sources,
        [None],
        "move wasm/vendor/two-face to the locked release (wasm/vendor/two-face/PATCHED.md)"
    );
}
