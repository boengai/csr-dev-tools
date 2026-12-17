//! The bridge output check over a JavaScript-built worker, the regex worker
//! (ADR-0040 §4): `bridges.json` declares `worker-regex` with the one file
//! `worker-regex/entry.js`, and the build ships its folder as
//! `assets/worker-regex-dxh<hex>/entry.js`. The check parses that entry as it
//! does a bridge's module, as built and as dx ships it: dx re-minifies it.

use gates::bridge_outputs::{Facts, check_bridges};
use serde_json::{Value, json};

/// The regex worker, which passes, and a bridge beside it. Each test breaks one
/// thing.
fn passing() -> Value {
    json!({
        "manifest": {
            "probe": { "entry": "src/probe.ts", "files": ["bridge-probe.js"] },
            "worker-regex": { "entry": "src/worker-regex.ts", "files": ["worker-regex/entry.js"] }
        },
        "dependencies": [],
        "sources": { "src/probe.ts": {}, "src/worker-regex.ts": {} },
        "symlinks": [],
        "outputs": {
            "bridge-probe.js": { "sha256": "aa" },
            "worker-regex/entry.js": {
                "sha256": "bb",
                "folder": "worker-regex-dxh0123456789abcdef",
                "shippedLoads": {}
            }
        },
        "notices": { "probe": {}, "worker-regex": {} },
        "embedded": {},
        "shipped": {
            "assets/bridge-probe-dxh01.js": "aa",
            "assets/worker-regex-dxh0123456789abcdef/entry.js": "re-minified"
        }
    })
}

fn found(facts: &Value) -> Result<Vec<(&'static str, String)>, String> {
    let facts = Facts::from_json(&facts.to_string())?;
    Ok(check_bridges(&facts, &[])
        .into_iter()
        .map(|finding| (finding.rule, finding.at))
        .collect())
}

fn at(rule: &'static str, at: &str) -> (&'static str, String) {
    (rule, at.to_owned())
}

#[test]
fn a_worker_entry_that_loads_nothing_passes() {
    assert_eq!(found(&passing()).unwrap(), vec![]);
}

#[test]
fn a_worker_entry_loads_nothing_by_a_name_of_its_own() {
    for (fact, specifier) in [
        ("imports", "./regex.js"),
        ("reexports", "./more.js"),
        ("fixedImports", "./later.js"),
        ("metaUrls", "./glue.js"),
        ("computedImports", "import(name)"),
    ] {
        let mut facts = passing();
        facts["outputs"]["worker-regex/entry.js"][fact] = json!([specifier]);
        assert_eq!(
            found(&facts).unwrap(),
            vec![at("bridge-output", "worker-regex/entry.js")],
            "{fact}"
        );
    }
}

#[test]
fn a_worker_declares_its_entry_and_only_that() {
    for files in [
        json!([]),
        json!(["worker-regex/entry.js", "worker-regex/extra.js"]),
        json!(["bridge-regex.js"]),
        json!(["entry.js"]),
    ] {
        let mut facts = passing();
        facts["manifest"]["worker-regex"]["files"] = files.clone();
        let rules: Vec<_> = found(&facts)
            .unwrap()
            .into_iter()
            .map(|(rule, _)| rule)
            .collect();
        assert!(rules.contains(&"bridge-manifest"), "{files}: {rules:?}");
    }
}

#[test]
fn only_a_javascript_worker_has_an_entry_in_the_manifest() {
    // `bcrypt` is a Rust worker: the build writes its entry from a template that
    // imports its glue, and the byte check reads its folder.
    let mut facts = passing();
    facts["manifest"]["worker-bcrypt"] =
        json!({ "entry": "src/worker-bcrypt.ts", "files": ["worker-bcrypt/entry.js"] });
    facts["sources"]["src/worker-bcrypt.ts"] = json!({});
    facts["notices"]["worker-bcrypt"] = json!({});
    facts["outputs"]["worker-bcrypt/entry.js"] = json!({ "sha256": "cc" });
    facts["shipped"]["assets/worker-bcrypt-dxh01/entry.js"] = json!("cc");
    assert!(
        found(&facts)
            .unwrap()
            .contains(&at("bridge-manifest", "worker-bcrypt")),
        "{:?}",
        found(&facts).unwrap()
    );
}

#[test]
fn a_file_of_the_worker_folder_the_manifest_does_not_declare_fails() {
    let mut facts = passing();
    facts["outputs"]["worker-regex/extra.js"] = json!({ "sha256": "dd" });
    // Not declared, and not shipped either.
    assert_eq!(
        found(&facts).unwrap(),
        vec![
            at("bridge-files", "worker-regex/extra.js"),
            at("bridge-shipped", "worker-regex/extra.js")
        ]
    );
    let mut facts = passing();
    facts["outputs"]
        .as_object_mut()
        .unwrap()
        .remove("worker-regex/entry.js");
    let findings = found(&facts).unwrap();
    assert!(
        findings.contains(&at("bridge-files", "worker-regex/entry.js")),
        "{findings:?}"
    );
}

const SHIPPED: &str = "assets/worker-regex-dxh0123456789abcdef/entry.js";

#[test]
fn the_script_dx_ships_is_parsed_too_whatever_its_bytes_are() {
    for (fact, specifier) in [
        ("imports", "./regex.js"),
        ("reexports", "./more.js"),
        ("fixedImports", "./later.js"),
        ("metaUrls", "./glue.js"),
        ("computedImports", "import(name)"),
    ] {
        let mut facts = passing();
        facts["outputs"]["worker-regex/entry.js"]["shippedLoads"][fact] = json!([specifier]);
        assert_eq!(
            found(&facts).unwrap(),
            vec![at("bridge-output", SHIPPED)],
            "{fact}"
        );
    }
}

#[test]
fn a_shipped_script_that_was_not_parsed_fails() {
    let mut facts = passing();
    facts["outputs"]["worker-regex/entry.js"]
        .as_object_mut()
        .unwrap()
        .remove("shippedLoads");
    assert_eq!(found(&facts).unwrap(), vec![at("bridge-shipped", SHIPPED)]);
}

#[test]
fn what_dx_ships_is_in_the_folder_the_build_wrote() {
    // Another build's folder: its name is a hash of what that build wrote.
    let stale = "assets/worker-regex-dxhfedcba9876543210/entry.js";
    let mut facts = passing();
    facts["shipped"].as_object_mut().unwrap().remove(SHIPPED);
    facts["shipped"][stale] = json!("re-minified");
    assert_eq!(found(&facts).unwrap(), vec![at("bridge-shipped", stale)]);
    // A reader that gave no folder is not taken to agree with any.
    let mut facts = passing();
    facts["outputs"]["worker-regex/entry.js"]
        .as_object_mut()
        .unwrap()
        .remove("folder");
    assert_eq!(found(&facts).unwrap(), vec![at("bridge-shipped", SHIPPED)]);
}

#[test]
fn what_dx_ships_is_what_the_build_wrote_no_more_and_no_less() {
    let mut facts = passing();
    facts["shipped"]
        .as_object_mut()
        .unwrap()
        .remove("assets/worker-regex-dxh0123456789abcdef/entry.js");
    assert_eq!(
        found(&facts).unwrap(),
        vec![at("bridge-shipped", "worker-regex/entry.js")]
    );
    // A file in the shipped folder that the build did not write.
    let mut facts = passing();
    facts["shipped"]["assets/worker-regex-dxh0123456789abcdef/other.js"] = json!("ee");
    assert_eq!(
        found(&facts).unwrap(),
        vec![at(
            "bridge-shipped",
            "assets/worker-regex-dxh0123456789abcdef/other.js"
        )]
    );
}

#[test]
fn a_shipped_javascript_worker_must_be_declared_so_that_its_output_is_parsed() {
    let mut facts = passing();
    facts["manifest"]
        .as_object_mut()
        .unwrap()
        .remove("worker-regex");
    facts["sources"]
        .as_object_mut()
        .unwrap()
        .remove("src/worker-regex.ts");
    facts["notices"]
        .as_object_mut()
        .unwrap()
        .remove("worker-regex");
    facts["outputs"]
        .as_object_mut()
        .unwrap()
        .remove("worker-regex/entry.js");
    // One finding, however many files the folder ships.
    facts["shipped"]["assets/worker-regex-dxh0123456789abcdef/other.js"] = json!("ee");
    assert_eq!(
        found(&facts).unwrap(),
        vec![at(
            "bridge-manifest",
            "assets/worker-regex-dxh0123456789abcdef/entry.js"
        )]
    );
}

#[test]
fn a_rust_workers_folder_is_the_byte_checks_alone() {
    let mut facts = passing();
    facts["shipped"]["assets/worker-bcrypt-dxh01/entry.js"] = json!("import './bcrypt.js'");
    facts["shipped"]["assets/worker-bcrypt-dxh01/bcrypt_bg.wasm"] = json!("ff");
    assert_eq!(found(&facts).unwrap(), vec![]);
}

#[test]
fn a_worker_folder_holds_entry_js_alone_so_it_bundles_no_package() {
    let mut facts = passing();
    facts["notices"]["worker-regex"] =
        json!({ "left-pad@1.0.0": { "licence": "MIT", "texts": ["MIT"] } });
    let findings = found(&facts).unwrap();
    assert_eq!(
        findings,
        vec![at("bridge-licence", "worker-regex/entry.js")]
    );
}

#[test]
fn a_worker_without_its_package_list_is_not_judged_silently() {
    let mut facts = passing();
    facts["notices"]
        .as_object_mut()
        .unwrap()
        .remove("worker-regex");
    assert_eq!(
        found(&facts).unwrap(),
        vec![at("bridge-licence", "worker-regex")]
    );
}

#[test]
fn a_bridge_beside_the_worker_is_judged_as_before() {
    let mut facts = passing();
    facts["outputs"]["bridge-probe.js"]["imports"] = json!(["left-pad"]);
    assert_eq!(
        found(&facts).unwrap(),
        vec![at("bridge-output", "bridge-probe.js")]
    );
}
