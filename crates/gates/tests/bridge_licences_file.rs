//! How a bridge's licences file is declared and shipped (docs/quality/gates.md
//! → "Engine bridges" → "Notices"). `bridge_notices.rs` judges what it holds.

use gates::bridge_outputs::{Facts, check_bridges};
use serde_json::{Value, json};

/// A bridge, `probe`, with its licences file, that passes. It bundles nothing
/// here, so only the rules over its files judge it.
fn licensed() -> Value {
    json!({
        "manifest": { "probe": {
            "entry": "src/probe.ts",
            "files": ["bridge-probe.js", "bridge-probe.LICENSES.txt"]
        } },
        "dependencies": [],
        "sources": { "src/probe.ts": {} },
        "symlinks": [],
        "outputs": {
            "bridge-probe.js": { "sha256": "aa" },
            "bridge-probe.LICENSES.txt": { "sha256": "bb", "text": "" }
        },
        "notices": { "probe": {} },
        "embedded": {},
        "shipped": {
            "assets/bridge-probe-dxh01.js": "aa",
            "licenses/bridge-probe.LICENSES.txt": "bb"
        }
    })
}

/// `(rule, at)` of each finding.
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

/// A bridge's licences file ships under its own name, unhashed, since the
/// module's banner names it, and with the bytes the build wrote. Under
/// `licenses/`, not `assets/`: `/assets/*` is cached as immutable, and a file
/// at a fixed URL would be kept for a year.
#[test]
fn a_licences_file_ships_under_the_name_the_banner_gives_it() {
    assert_eq!(found(&licensed()).unwrap(), vec![]);

    let unshipped = || {
        let mut facts = licensed();
        facts["shipped"] = json!({ "assets/bridge-probe-dxh01.js": "aa" });
        facts
    };
    assert_eq!(
        found(&unshipped()).unwrap(),
        vec![at("bridge-shipped", "bridge-probe.LICENSES.txt")]
    );
    let findings = check_bridges(&Facts::from_json(&unshipped().to_string()).unwrap(), &[]);
    assert!(
        findings[0].message.contains("with_hash_suffix(false)"),
        "{findings:#?}"
    );

    // Under a hashed name, nothing is where the banner says.
    let mut facts = unshipped();
    facts["shipped"]["assets/bridge-probe.LICENSES-dxh02.txt"] = json!("bb");
    assert_eq!(
        found(&facts).unwrap(),
        vec![
            at("bridge-shipped", "assets/bridge-probe.LICENSES-dxh02.txt"),
            at("bridge-shipped", "bridge-probe.LICENSES.txt"),
        ]
    );

    // Left under assets/ at its own name, it is unhashed in a cached folder: not shipped.
    let mut facts = unshipped();
    facts["shipped"]["assets/bridge-probe.LICENSES.txt"] = json!("bb");
    assert_eq!(
        found(&facts).unwrap(),
        vec![
            at("bridge-shipped", "assets/bridge-probe.LICENSES.txt"),
            at("bridge-shipped", "bridge-probe.LICENSES.txt"),
        ]
    );

    let mut facts = licensed();
    facts["shipped"]["licenses/bridge-probe.LICENSES.txt"] = json!("changed");
    assert_eq!(
        found(&facts).unwrap(),
        vec![at("bridge-shipped", "licenses/bridge-probe.LICENSES.txt")]
    );

    // One the build never wrote.
    let mut facts = licensed();
    facts["shipped"]["licenses/bridge-by-hand.LICENSES.txt"] = json!("cc");
    assert_eq!(
        found(&facts).unwrap(),
        vec![at("bridge-shipped", "licenses/bridge-by-hand.LICENSES.txt")]
    );
}

/// `.txt` is a bridge's file only as its own licences file.
#[test]
fn a_manifest_s_only_text_file_is_the_bridge_s_licences_file() {
    for file in [
        "bridge-other.LICENSES.txt",
        "bridge-probe.NOTES.txt",
        "bridge-probe.txt",
    ] {
        let mut facts = licensed();
        facts["manifest"]["probe"]["files"] =
            json!(["bridge-probe.js", "bridge-probe.LICENSES.txt", file]);
        facts["outputs"][file] = json!({ "sha256": "bb" });
        let found = found(&facts).unwrap();
        assert!(
            found.contains(&at("bridge-manifest", file)),
            "{file}: {found:?}"
        );
    }
}
