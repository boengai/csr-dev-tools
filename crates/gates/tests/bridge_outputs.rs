//! The bridge output check (docs/quality/gates.md → "Engine bridges"): each
//! bridge ships exactly the files it declares, each loading nothing but what
//! Rust hands it, and bundles only npm packages the licence check judged.

use gates::bridge_outputs::{COMPUTED_IMPORTS, Facts, check_bridges};
use serde_json::{Value, json};

/// One bridge, `probe`, that passes. Each test breaks one thing in it.
fn passing() -> Value {
    json!({
        "manifest": { "probe": { "entry": "src/probe.ts", "files": ["bridge-probe.js"] } },
        "dependencies": [],
        "sources": { "src/probe.ts": {} },
        "symlinks": [],
        "outputs": { "bridge-probe.js": { "sha256": "aa" } },
        "notices": { "probe": {} },
        "shipped": { "assets/bridge-probe-dxh01.js": "aa" }
    })
}

/// `(rule, at)` of each finding, with `computed` as the allow-list.
fn found(facts: &Value, computed: &[(&str, &str)]) -> Result<Vec<(&'static str, String)>, String> {
    let facts = Facts::from_json(&facts.to_string())?;
    Ok(check_bridges(&facts, computed)
        .into_iter()
        .map(|finding| (finding.rule, finding.at))
        .collect())
}

const NONE: [(&str, &str); 0] = [];

fn at(rule: &'static str, at: &str) -> (&'static str, String) {
    (rule, at.to_owned())
}

#[test]
fn a_self_contained_bridge_passes() {
    assert_eq!(found(&passing(), &NONE).unwrap(), vec![]);
}

#[test]
fn an_output_loads_nothing_by_a_name_of_its_own() {
    for (fact, specifier) in [
        ("imports", "left-pad"),
        ("reexports", "./shared.js"),
        ("fixedImports", "./chunk.js"),
        ("metaUrls", "./worker.js"),
    ] {
        let mut facts = passing();
        facts["outputs"]["bridge-probe.js"][fact] = json!([specifier]);
        let facts = Facts::from_json(&facts.to_string()).unwrap();
        // Even the bridges on the allow-list: it covers computed import() only.
        let findings = check_bridges(&facts, &[("probe", "x")]);
        assert_eq!(findings.len(), 1, "{fact}: {findings:#?}");
        assert_eq!(findings[0].rule, "bridge-output");
        assert!(findings[0].message.contains(specifier), "{findings:#?}");
    }
}

#[test]
fn a_computed_import_needs_its_bridge_on_the_allow_list() {
    let mut facts = passing();
    facts["outputs"]["bridge-probe.js"]["computedImports"] = json!(["import(e)"]);
    assert_eq!(
        found(&facts, &[("monaco", "the diff module")]).unwrap(),
        vec![at("bridge-output", "bridge-probe.js")]
    );
    assert_eq!(found(&facts, &[("probe", "x")]).unwrap(), vec![]);

    // One entry allows one: a second is a new URL nobody has named.
    facts["outputs"]["bridge-probe.js"]["computedImports"] = json!(["import(e)", "import(t)"]);
    assert_eq!(
        found(&facts, &[("probe", "x")]).unwrap(),
        vec![at("bridge-output", "probe")]
    );
}

#[test]
fn the_allow_list_is_the_two_adr_0033_names() {
    let bridges: Vec<&str> = COMPUTED_IMPORTS.iter().map(|(bridge, _)| *bridge).collect();
    assert_eq!(bridges, vec!["monaco", "pdfjs"]);
    assert!(COMPUTED_IMPORTS.iter().all(|(_, url)| !url.is_empty()));
}

#[test]
fn a_bridge_emits_exactly_the_files_it_declares() {
    let mut facts = passing();
    facts["manifest"]["probe"]["files"] = json!(["bridge-probe.js", "bridge-probe.worker.js"]);
    facts["outputs"]["chunk.js"] = json!({ "sha256": "bb" });
    facts["shipped"]["assets/chunk-dxh02.js"] = json!("bb");
    let mut found = found(&facts, &NONE).unwrap();
    found.sort();
    assert_eq!(
        found,
        vec![
            at("bridge-files", "bridge-probe.worker.js"),
            at("bridge-files", "chunk.js"),
            // dx did not ship it as a bridge's file.
            at("bridge-shipped", "chunk.js"),
        ]
    );
}

#[test]
fn a_manifest_names_each_file_for_its_bridge() {
    let mut facts = passing();
    // No bridge at all would pass every other rule over nothing.
    facts["manifest"] = json!({});
    facts["outputs"] = json!({});
    facts["shipped"] = json!({});
    assert_eq!(
        found(&facts, &NONE).unwrap(),
        vec![at("bridge-manifest", "bridges.json")]
    );

    let mut facts = passing();
    facts["manifest"]["Bad_Name"] = json!({ "entry": "src/probe.ts", "files": [] });
    facts["notices"]["Bad_Name"] = json!({});
    facts["manifest"]["probe"]["files"] = json!(["bridge-probe.js", "bridge-other.js"]);
    facts["outputs"]["bridge-other.js"] = json!({ "sha256": "bb" });
    facts["shipped"]["assets/bridge-other-dxh02.js"] = json!("bb");
    assert_eq!(
        found(&facts, &NONE).unwrap(),
        vec![
            // not a name, and no module
            at("bridge-manifest", "Bad_Name"),
            at("bridge-manifest", "Bad_Name"),
            // another bridge's file
            at("bridge-manifest", "bridge-other.js"),
        ]
    );
}

#[test]
fn what_ships_is_what_was_parsed() {
    // dx changed the bytes (its minifier, say), and a bridge-named file that
    // the bridge build never wrote.
    let mut facts = passing();
    facts["shipped"] = json!({
        "assets/bridge-probe-dxh01.js": "changed",
        "assets/bridge-by-hand-dxh02.js": "cc"
    });
    assert_eq!(
        found(&facts, &NONE).unwrap(),
        vec![
            at("bridge-shipped", "assets/bridge-by-hand-dxh02.js"),
            at("bridge-shipped", "assets/bridge-probe-dxh01.js"),
        ]
    );
    // No asset!() for it, so the build never shipped it.
    facts["shipped"] = json!({});
    assert_eq!(
        found(&facts, &NONE).unwrap(),
        vec![at("bridge-shipped", "bridge-probe.js")]
    );
}

#[test]
fn a_bridge_bundles_only_what_its_package_declares() {
    let mut facts = passing();
    facts["dependencies"] = json!(["@codemirror/view", "declared"]);
    facts["sources"]["src/probe.ts"] = json!({
        "imports": ["@codemirror/view", "declared/sub", "./near", "../loader.js",
                    "dompurify", "@codemirror/state", "node:fs"],
        "reexports": ["../../../../src/utils/aes", "../node_modules/left-pad/index.js"],
        "fixedImports": ["/etc/hosts"]
    });
    let findings = check_bridges(&Facts::from_json(&facts.to_string()).unwrap(), &NONE);
    let named: Vec<&str> = findings
        .iter()
        .map(|finding| finding.message.split('`').nth(1).unwrap_or_default())
        .collect();
    assert_eq!(
        named,
        vec![
            "dompurify",
            "@codemirror/state",
            "node:fs",
            "../../../../src/utils/aes",
            "../node_modules/left-pad/index.js",
            "/etc/hosts",
        ],
        "{findings:#?}"
    );
    assert!(findings.iter().all(|f| f.rule == "bridge-source"));

    // An entry outside the package would carry its imports out of reach.
    let mut facts = passing();
    facts["manifest"]["probe"]["entry"] = json!("../../ui/probe.ts");
    assert_eq!(
        found(&facts, &NONE).unwrap(),
        vec![at("bridge-source", "bridges.json")]
    );
}

/// Vite bundles files for these with no import in the output for the other
/// rules to read, so no source may hold one.
#[test]
fn a_source_bundles_files_only_by_a_fixed_import() {
    let mut facts = passing();
    facts["sources"]["src/probe.ts"] = json!({
        "expansions": ["import.meta.glob"],
        "metaUrls": ["./inside.wasm", "../../outside.wasm"]
    });
    let findings = check_bridges(&Facts::from_json(&facts.to_string()).unwrap(), &NONE);
    let named: Vec<(&str, &str)> = findings
        .iter()
        .map(|f| (f.rule, f.message.split('`').nth(1).unwrap_or_default()))
        .collect();
    assert_eq!(
        named,
        vec![
            ("bridge-source", "../../outside.wasm"),
            ("bridge-source", "import.meta.glob"),
        ],
        "{findings:#?}"
    );
}

/// An import through a link reads as one of the package's own files, and Vite
/// bundles whatever the link reaches, which no other rule reads.
#[test]
fn a_bridges_package_holds_no_symlink() {
    let mut facts = passing();
    facts["sources"]["src/probe.ts"] = json!({ "imports": ["./linked/outside"] });
    facts["symlinks"] = json!(["src/linked"]);
    assert_eq!(
        found(&facts, &NONE).unwrap(),
        vec![at("bridge-source", "src/linked")]
    );
}

/// The comment the bridge build writes at the head of a module, as the
/// reader gives it: without its delimiters.
const NOTICES: &str = "!\nleft@1.0.0, right@2.0.0\n\nMIT License\nCopyright A\n\n----\n\nNOTICE B\n";

/// A bridge that bundles two packages under one text and one under another.
fn bundling() -> Value {
    let mut facts = passing();
    facts["notices"]["probe"] = json!({
        "left@1.0.0": ["MIT License\nCopyright A"],
        "right@2.0.0": ["MIT License\nCopyright A", "NOTICE B"]
    });
    facts["outputs"]["bridge-probe.js"]["legalComments"] = json!([NOTICES]);
    facts
}

#[test]
fn a_module_that_carries_each_bundled_package_s_notice_passes() {
    assert_eq!(found(&bundling(), &NONE).unwrap(), vec![]);
}

/// The packages whose notices the module is reported to lack.
fn lacking(facts: &Value) -> Vec<String> {
    let facts = Facts::from_json(&facts.to_string()).unwrap();
    check_bridges(&facts, &NONE)
        .iter()
        .map(|finding| {
            assert_eq!(finding.rule, "bridge-licence", "{finding}");
            assert_eq!(finding.at, "bridge-probe.js", "{finding}");
            let named = finding.message.split('`').nth(1);
            named.unwrap_or_default().to_owned()
        })
        .collect()
}

#[test]
fn each_bundled_package_needs_its_name_and_every_licence_file() {
    // No comment at all, as the build wrote before it carried notices.
    let mut facts = bundling();
    facts["outputs"]["bridge-probe.js"]["legalComments"] = json!([]);
    assert_eq!(lacking(&facts), vec!["left@1.0.0", "right@2.0.0"]);

    // The text of one of right's two files is missing.
    let mut facts = bundling();
    facts["outputs"]["bridge-probe.js"]["legalComments"] =
        json!([NOTICES.replace("NOTICE B", "")]);
    assert_eq!(lacking(&facts), vec!["right@2.0.0"]);

    // left's text is there, under the other package's name.
    let mut facts = bundling();
    facts["outputs"]["bridge-probe.js"]["legalComments"] =
        json!([NOTICES.replace("left@1.0.0, ", "")]);
    assert_eq!(lacking(&facts), vec!["left@1.0.0"]);

    // The name in one comment says nothing about the text in another.
    let mut facts = bundling();
    facts["outputs"]["bridge-probe.js"]["legalComments"] =
        json!(["! left@1.0.0, right@2.0.0", "!MIT License\nCopyright A\nNOTICE B"]);
    assert_eq!(lacking(&facts), vec!["left@1.0.0", "right@2.0.0"]);

    // Another version's notice is not this one's.
    let mut facts = bundling();
    facts["outputs"]["bridge-probe.js"]["legalComments"] =
        json!([NOTICES.replace("left@1.0.0", "left@1.0.01")]);
    assert_eq!(lacking(&facts), vec!["left@1.0.0"]);
}

/// A comment cannot hold `*/`, so the build spaces it out, and it writes LF.
#[test]
fn a_notice_is_compared_as_a_comment_can_hold_it() {
    let mut facts = bundling();
    facts["notices"]["probe"] = json!({ "left@1.0.0": ["\r\nsrc/*.js, then */\r\nend\r\n"] });
    facts["outputs"]["bridge-probe.js"]["legalComments"] =
        json!(["!\nleft@1.0.0\n\nsrc/*.js, then * /\nend\n"]);
    assert_eq!(lacking(&facts), Vec::<String>::new());
}

#[test]
fn a_package_with_no_licence_text_cannot_be_carried() {
    for texts in [json!([]), json!(["  \n"])] {
        let mut facts = bundling();
        facts["notices"]["probe"]["bare@1.0.0"] = texts;
        assert_eq!(lacking(&facts), vec!["bare@1.0.0"]);
    }
}

/// A bridge the reader listed no packages for would pass over nothing.
#[test]
fn every_declared_bridge_has_its_packages_listed() {
    let mut facts = passing();
    facts["notices"] = json!({});
    assert_eq!(
        found(&facts, &NONE).unwrap(),
        vec![at("bridge-licence", "probe")]
    );
}

#[test]
fn facts_that_are_not_the_reader_s_shape_are_an_error() {
    for part in [
        "manifest",
        "dependencies",
        "sources",
        "symlinks",
        "outputs",
        "notices",
        "shipped",
    ] {
        let mut facts = passing();
        facts.as_object_mut().unwrap().remove(part);
        assert!(found(&facts, &NONE).is_err(), "read without {part}");
    }
    assert!(Facts::from_json("[]").is_err());
}

/// CI's bridge output check, over what `scripts/read-bridges.mjs` read:
/// `GATES_BRIDGES` is a file holding its output.
///
/// `#[ignore]`d so a plain `cargo test` skips it; a missing variable fails.
#[test]
#[ignore = "CI runs it over the bridges it built"]
fn bridge_check() {
    let path = std::env::var("GATES_BRIDGES")
        .map_err(|_| "GATES_BRIDGES is not set; check-bridges.sh sets it")
        .unwrap();
    let facts = Facts::from_json(&std::fs::read_to_string(path).unwrap()).unwrap();
    let report: Vec<String> = check_bridges(&facts, &COMPUTED_IMPORTS)
        .iter()
        .map(ToString::to_string)
        .collect();
    assert!(report.is_empty(), "{}", report.join("\n"));
}
