//! The cache rule's safety check (docs/quality/gates.md → "Cache rule for
//! `/assets/*`"): every file under `assets/` has a content hash in its name or
//! its folder's, since the build's `_headers` serves it as immutable.

use std::collections::BTreeMap;

use gates::asset_names::check_asset_names;
use gates::bytes::Build;

fn build(paths: &[&str]) -> Build {
    Build {
        files: paths.iter().map(|path| ((*path).to_owned(), 1)).collect(),
        pages: BTreeMap::new(),
    }
}

fn unhashed(paths: &[&str]) -> Vec<String> {
    check_asset_names(&build(paths))
        .into_iter()
        .map(|finding| finding.at)
        .collect()
}

#[test]
fn a_build_of_hashed_files_passes() {
    assert_eq!(
        unhashed(&[
            "index.html",
            "tools/hash-generator/index.html",
            "_headers",
            "favicon/favicon.ico",
            "licenses/bridge-dompurify.LICENSES.txt",
            "assets/app_bg-dxh0123456789abcdef.wasm",
            "assets/module_0_HashGeneratorEntry-dxh0123456789abcdef.wasm",
            "assets/chunk_3_split-dxh0123456789abcdef.wasm",
            "assets/app-dxh0123456789abcdef.js",
            "assets/stylesheet-dxh0123456789abcdef.css",
            "assets/modnet-dxh0123456789abcdef.onnx",
            "assets/SpaceMono-dxh0123456789abcdef.woff2",
            "assets/bridge-monaco.editor-dxh0123456789abcdef.css",
            // A worker's files keep their names: the folder carries the hash.
            "assets/worker-regex-dxh0123456789abcdef/entry.js",
            "assets/worker-bcrypt-dxh0123456789abcdef/bcrypt_bg.wasm",
            // A folder anywhere above the file, and a name with no extension.
            "assets/worker-regex-dxh0123456789abcdef/inner/entry.js",
            "assets/plain/app-dxh0123456789abcdef.js",
            "assets/data-dxh0123456789abcdef",
            // The fewest digits.
            "assets/app-dxh01234567.js",
        ]),
        Vec::<String>::new()
    );
}

/// Each kind of file the cache rule reaches, once, with no hash.
#[test]
fn a_file_under_assets_with_no_hash_fails() {
    let paths = [
        "assets/app.js",
        "assets/app_bg.wasm",
        "assets/worker-regex/entry.js",
        "assets/modnet.onnx",
        "assets/SpaceMono.woff2",
        "assets/bridge-dompurify.LICENSES.txt",
        "assets/stylesheet.css",
        "assets/data.json",
        "assets/no-extension",
    ];
    assert_eq!(unhashed(&paths), {
        let mut sorted = paths.to_vec();
        sorted.sort_unstable();
        sorted
    });
}

#[test]
fn a_finding_says_what_to_do() {
    let findings = check_asset_names(&build(&["assets/bridge-dompurify.LICENSES.txt"]));
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].rule, "asset-hash");
    assert!(
        findings[0]
            .message
            .contains("move a file that must keep its URL out of assets/")
    );
}

/// Only a real hash counts: dx's, or the worker build's, of at least eight hex digits (seven fail).
#[test]
fn a_name_that_only_looks_hashed_fails() {
    assert_eq!(
        unhashed(&[
            // No digits, short, not hex, and a hash with nothing before it.
            "assets/app-dxh.js",
            "assets/app-dxh01.js",
            "assets/app-dxh0123456.js",
            "assets/app-dxhzzzzzzzzzzzz.js",
            "assets/-dxh0123456789abcdef.js",
            // The hash must end the stem, before the extension.
            "assets/app-dxh0123456789abcdef-old.js",
            // Not in the folder's name, nor in a folder above a file with a plain name.
            "assets/worker-regex-dxh/entry.js",
            "assets/dxh0123456789abcdef/entry.js",
            // The extension is not the stem: a hash after it is no hash.
            "assets/app.js-dxh0123456789abcdef",
        ]),
        vec![
            "assets/-dxh0123456789abcdef.js",
            "assets/app-dxh.js",
            "assets/app-dxh01.js",
            "assets/app-dxh0123456.js",
            "assets/app-dxh0123456789abcdef-old.js",
            "assets/app-dxhzzzzzzzzzzzz.js",
            "assets/app.js-dxh0123456789abcdef",
            "assets/dxh0123456789abcdef/entry.js",
            "assets/worker-regex-dxh/entry.js",
        ]
    );
}

/// Only `/assets/` is cached for good, so a fixed URL elsewhere is not judged.
#[test]
fn a_file_outside_assets_is_not_judged() {
    assert_eq!(
        unhashed(&["assetsx/app.js", "licenses/a.LICENSES.txt", "robots.txt"]),
        Vec::<String>::new()
    );
}
