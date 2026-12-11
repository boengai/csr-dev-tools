//! The cache rule's safety check (docs/quality/gates.md → "Cache rule for
//! `/assets/*`"): every file under `assets/` has a content hash in its name or
//! its folder's, since the build's `_headers` serves it as immutable.

use std::collections::BTreeMap;

use gates::asset_names::{NOT_FOUND_PAGE_MAX_BYTES, check_asset_names};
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

fn build_of(files: &[(&str, u64)]) -> Build {
    Build {
        files: files
            .iter()
            .map(|(path, bytes)| ((*path).to_owned(), *bytes))
            .collect(),
        pages: BTreeMap::new(),
    }
}

/// The page a missing file under `assets/` answers with keeps its name: the
/// static host takes the `404.html` of that folder, so it cannot carry a hash.
#[test]
fn the_not_found_page_passes_by_its_one_name() {
    assert_eq!(unhashed(&["assets/404.html"]), Vec::<String>::new());
}

/// The exception is that one path and no other: a near miss, another folder, a
/// differing case or another file in the folder is a file with no hash.
#[test]
fn only_the_exact_not_found_page_is_exempt() {
    assert_eq!(
        unhashed(&[
            "assets/404.htm",
            "assets/404.html.map",
            "assets/404.HTML",
            "assets/not-found.html",
            "assets/tools/404.html",
            "assets/worker-regex/404.html",
            "assets/404/index.html",
        ]),
        vec![
            "assets/404.HTML",
            "assets/404.htm",
            "assets/404.html.map",
            "assets/404/index.html",
            "assets/not-found.html",
            "assets/tools/404.html",
            "assets/worker-regex/404.html",
        ]
    );
}

/// The exemption is for a few words: a file that grows under that name fails.
#[test]
fn a_not_found_page_over_the_byte_limit_fails() {
    let at_limit = build_of(&[("assets/404.html", NOT_FOUND_PAGE_MAX_BYTES)]);
    assert_eq!(check_asset_names(&at_limit).len(), 0);

    let over = build_of(&[("assets/404.html", NOT_FOUND_PAGE_MAX_BYTES + 1)]);
    let findings = check_asset_names(&over);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].rule, "asset-hash");
    assert_eq!(findings[0].at, "assets/404.html");
    assert!(findings[0].message.contains("a few words"));
}

/// The page is exempt on its own: a hashed file or an unhashed one beside it is
/// judged as before.
#[test]
fn the_exemption_does_not_reach_its_neighbours() {
    assert_eq!(
        unhashed(&[
            "assets/404.html",
            "assets/app.js",
            "assets/app-dxh0123456789abcdef.js"
        ]),
        vec!["assets/app.js"]
    );
}

/// The cap is 512 bytes, written out here so a change of the constant is a change
/// of this test too.
#[test]
fn the_not_found_page_limit_is_512_bytes_brotli() {
    assert_eq!(NOT_FOUND_PAGE_MAX_BYTES, 512);
    assert_eq!(
        check_asset_names(&build_of(&[("assets/404.html", 512)])).len(),
        0
    );
    assert_eq!(
        check_asset_names(&build_of(&[("assets/404.html", 513)])).len(),
        1
    );
}
