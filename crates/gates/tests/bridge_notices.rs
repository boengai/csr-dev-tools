//! The licence notices of the Engine bridges (docs/quality/gates.md → "Engine
//! bridges" → "Notices"): each bridge's module carries the notice of every
//! package it bundles. `bridge_outputs.rs` holds the rest of the check.

use gates::bridge_outputs::{Facts, check_bridges};
use serde_json::{Value, json};

/// The comment the bridge build writes at the head of a module, as the
/// reader gives it: without its delimiters.
const NOTICES: &str =
    "!\nleft@1.0.0, right@2.0.0\n\nMIT License\nCopyright A\n\n----\n\nNOTICE B\n";

/// A bridge that bundles two packages under one text and one under another.
fn bundling() -> Value {
    json!({
        "manifest": { "probe": { "entry": "src/probe.ts", "files": ["bridge-probe.js"] } },
        "dependencies": [],
        "sources": { "src/probe.ts": {} },
        "symlinks": [],
        "outputs": { "bridge-probe.js": { "sha256": "aa", "legalComments": [NOTICES] } },
        "notices": { "probe": {
            "left@1.0.0": ["MIT License\nCopyright A"],
            "right@2.0.0": ["MIT License\nCopyright A", "NOTICE B"]
        } },
        "shipped": { "assets/bridge-probe-dxh01.js": "aa" }
    })
}

#[test]
fn a_module_that_carries_each_bundled_package_s_notice_passes() {
    assert_eq!(lacking(&bundling()).unwrap(), Vec::<String>::new());
}

/// The packages whose notices the module is reported to lack. Any other
/// finding is listed whole, so no expected list matches it.
fn lacking(facts: &Value) -> Result<Vec<String>, String> {
    let facts = Facts::from_json(&facts.to_string())?;
    Ok(check_bridges(&facts, &[])
        .iter()
        .map(|finding| match finding.message.split('`').nth(1) {
            Some(package)
                if (finding.rule, finding.at.as_str()) == ("bridge-licence", "bridge-probe.js") =>
            {
                package.to_owned()
            }
            _ => finding.to_string(),
        })
        .collect())
}

#[test]
fn each_bundled_package_needs_its_name_and_every_licence_file() {
    // No comment at all, as the build wrote before it carried notices.
    let mut facts = bundling();
    facts["outputs"]["bridge-probe.js"]["legalComments"] = json!([]);
    assert_eq!(lacking(&facts).unwrap(), vec!["left@1.0.0", "right@2.0.0"]);

    // The text of one of right's two files is missing.
    let mut facts = bundling();
    facts["outputs"]["bridge-probe.js"]["legalComments"] = json!([NOTICES.replace("NOTICE B", "")]);
    assert_eq!(lacking(&facts).unwrap(), vec!["right@2.0.0"]);

    // left's text is there, under the other package's name.
    let mut facts = bundling();
    facts["outputs"]["bridge-probe.js"]["legalComments"] =
        json!([NOTICES.replace("left@1.0.0, ", "")]);
    assert_eq!(lacking(&facts).unwrap(), vec!["left@1.0.0"]);

    // The name in one comment says nothing about the text in another.
    let mut facts = bundling();
    facts["outputs"]["bridge-probe.js"]["legalComments"] = json!([
        "! left@1.0.0, right@2.0.0",
        "!MIT License\nCopyright A\nNOTICE B"
    ]);
    assert_eq!(lacking(&facts).unwrap(), vec!["left@1.0.0", "right@2.0.0"]);

    // Another version's notice is not this one's.
    let mut facts = bundling();
    facts["outputs"]["bridge-probe.js"]["legalComments"] =
        json!([NOTICES.replace("left@1.0.0", "left@1.0.01")]);
    assert_eq!(lacking(&facts).unwrap(), vec!["left@1.0.0"]);
}

/// A comment cannot hold `*/`, so the build spaces it out, and it writes LF.
#[test]
fn a_notice_is_compared_as_a_comment_can_hold_it() {
    let mut facts = bundling();
    // JavaScript's `trim` takes a byte order mark off; Rust's does not.
    facts["notices"]["probe"] =
        json!({ "left@1.0.0": ["\u{feff}\r\nsrc/*.js, then */\r\nend\r\n"] });
    facts["outputs"]["bridge-probe.js"]["legalComments"] =
        json!(["!\nleft@1.0.0\n\nsrc/*.js, then * /\nend\n"]);
    assert_eq!(lacking(&facts).unwrap(), Vec::<String>::new());
}

#[test]
fn a_package_with_no_licence_text_cannot_be_carried() {
    for texts in [json!([]), json!(["  \n"]), json!(["\u{feff}"])] {
        let mut facts = bundling();
        facts["notices"]["probe"]["bare@1.0.0"] = texts;
        assert_eq!(lacking(&facts).unwrap(), vec!["bare@1.0.0"]);
    }
}

/// A bridge the reader listed no packages for would pass over nothing.
#[test]
fn every_declared_bridge_has_its_packages_listed() {
    let mut facts = bundling();
    facts["notices"] = json!({});
    let facts = Facts::from_json(&facts.to_string()).unwrap();
    let found: Vec<(&str, String)> = check_bridges(&facts, &[])
        .into_iter()
        .map(|finding| (finding.rule, finding.at))
        .collect();
    assert_eq!(found, vec![("bridge-licence", "probe".to_owned())]);
}
