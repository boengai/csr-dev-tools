//! The licence notices of the Engine bridges (docs/quality/gates.md → "Engine
//! bridges" → "Notices"): beside its module, each bridge ships a licences file
//! that covers every package it bundles, and the module's banner names it.
//! `bridge_outputs.rs` holds the rest of the check.

use gates::bridge_outputs::{Facts, check_bridges};
use serde_json::{Value, json};

/// The line between a licences file's sections, as the build writes it.
const DIVIDER: &str =
    "================================================================================";

/// The banner, as the reader gives a legal comment: without its delimiters.
const BANNER: &str = "! Licences: /licenses/bridge-probe.LICENSES.txt ";

/// A licences file as the build writes it: for each package, its name and
/// version, its licence id, and its texts.
fn licences_file(sections: &[(&str, &str, &str)]) -> String {
    let sections: Vec<String> = sections
        .iter()
        .map(|(package, licence, text)| {
            format!("\n{DIVIDER}\n{package}\nLicence: {licence}\n{DIVIDER}\n\n{text}\n")
        })
        .collect();
    format!(
        "Licences of the packages that bridge-probe.js bundles.\n{}",
        sections.concat()
    )
}

const LEFT: (&str, &str, &str) = ("left@1.0.0", "MIT", "MIT License\nCopyright A");
const RIGHT: (&str, &str, &str) = (
    "right@2.0.0",
    "MIT OR Apache-2.0",
    "MIT License\nCopyright A\n\nNOTICE B",
);

/// A bridge that bundles two packages.
fn bundling() -> Value {
    json!({
        "manifest": { "probe": {
            "entry": "src/probe.ts",
            "files": ["bridge-probe.js", "bridge-probe.LICENSES.txt"]
        } },
        "dependencies": [],
        "sources": { "src/probe.ts": {} },
        "symlinks": [],
        "outputs": {
            "bridge-probe.js": { "sha256": "aa", "legalComments": [BANNER] },
            "bridge-probe.LICENSES.txt": { "sha256": "bb", "text": licences_file(&[LEFT, RIGHT]) }
        },
        "notices": { "probe": {
            "left@1.0.0": { "licence": "MIT", "texts": ["MIT License\nCopyright A"] },
            "right@2.0.0": {
                "licence": "MIT OR Apache-2.0",
                "texts": ["MIT License\nCopyright A", "NOTICE B"]
            }
        } },
        "embedded": {},
        "shipped": {
            "assets/bridge-probe-dxh01.js": "aa",
            "licenses/bridge-probe.LICENSES.txt": "bb"
        }
    })
}

/// Each finding as `rule at: message`.
fn found(facts: &Value) -> Result<Vec<String>, String> {
    let facts = Facts::from_json(&facts.to_string())?;
    Ok(check_bridges(&facts, &[])
        .iter()
        .map(|finding| format!("{} {}: {}", finding.rule, finding.at, finding.message))
        .collect())
}

#[test]
fn a_bridge_with_its_banner_and_licences_file_passes() {
    assert_eq!(found(&bundling()).unwrap(), Vec::<String>::new());
}

/// What each `bridge-licence` finding is at, and the first thing its message
/// quotes. Any other finding is listed whole, so no expected list matches it.
/// A banner that names a path the build does not ship is `banners`'.
fn lacking(facts: &Value) -> Result<Vec<String>, String> {
    let facts = Facts::from_json(&facts.to_string())?;
    Ok(check_bridges(&facts, &[])
        .iter()
        .filter(|finding| !finding.message.starts_with("its banner names"))
        .map(|finding| match finding.rule {
            "bridge-licence" => {
                let quoted = finding.message.split('`').nth(1).unwrap_or("-");
                format!("{} {quoted}", finding.at)
            }
            _ => finding.to_string(),
        })
        .collect())
}

/// Where each banner that names a path the build does not ship is, and the path.
fn banners(facts: &Value) -> Result<Vec<String>, String> {
    let facts = Facts::from_json(&facts.to_string())?;
    Ok(check_bridges(&facts, &[])
        .iter()
        .filter(|finding| finding.message.starts_with("its banner names"))
        .map(|finding| format!("{} {}", finding.at, finding.message.split('`').nth(1).unwrap_or("-")))
        .collect())
}

fn with_file(sections: &[(&str, &str, &str)]) -> Value {
    let mut facts = bundling();
    facts["outputs"]["bridge-probe.LICENSES.txt"]["text"] = json!(licences_file(sections));
    facts
}

/// The file does not cover these packages.
fn uncovered(packages: &[&str]) -> Vec<String> {
    packages
        .iter()
        .map(|package| format!("bridge-probe.LICENSES.txt {package}"))
        .collect()
}

#[test]
fn the_module_s_banner_names_its_licences_file() {
    let missing =
        vec!["bridge-probe.js /*! Licences: /licenses/bridge-probe.LICENSES.txt */".to_owned()];
    for comments in [
        json!([]),
        // A comment that only mentions the file is no banner.
        json!(["! @license: see /licenses/bridge-probe.LICENSES.txt, or not "]),
    ] {
        let mut facts = bundling();
        facts["outputs"]["bridge-probe.js"]["legalComments"] = comments;
        assert_eq!(lacking(&facts).unwrap(), missing);
    }
}

/// A banner that names a path the build does not ship under `licenses/` points at nothing.
#[test]
fn a_banner_names_a_path_the_build_ships() {
    let mut facts = bundling();
    // The name alone, as the build wrote it until the banner named the folder: nothing is
    // served at `/bridge-probe.LICENSES.txt`, and the module is in `assets/`.
    facts["outputs"]["bridge-probe.js"]["legalComments"] = json!(["! Licences: bridge-probe.LICENSES.txt "]);
    assert_eq!(banners(&facts).unwrap(), vec!["bridge-probe.js bridge-probe.LICENSES.txt"]);
    assert_eq!(
        lacking(&facts).unwrap(),
        vec!["bridge-probe.js /*! Licences: /licenses/bridge-probe.LICENSES.txt */"]
    );

    // Another bridge's file, in the folder, but not in the build.
    facts["outputs"]["bridge-probe.js"]["legalComments"] =
        json!([BANNER, "! Licences: /licenses/bridge-probe-lang.LICENSES.txt "]);
    assert_eq!(banners(&facts).unwrap(), vec!["bridge-probe.js /licenses/bridge-probe-lang.LICENSES.txt"]);

    // A file of the build under `assets/`, which the host caches as immutable, is no path a banner may name.
    facts["outputs"]["bridge-probe.js"]["legalComments"] = json!([BANNER, "! Licences: /assets/bridge-probe-dxh01.js "]);
    assert_eq!(banners(&facts).unwrap(), vec!["bridge-probe.js /assets/bridge-probe-dxh01.js"]);

    // A banner of a worker's file is held to it too, and the real one passes.
    let mut facts = bundling();
    facts["manifest"]["probe"]["files"] = json!(["bridge-probe.js", "bridge-probe.LICENSES.txt", "bridge-probe.ts.worker.js"]);
    facts["outputs"]["bridge-probe.ts.worker.js"] = json!({ "sha256": "cc", "legalComments": ["! Licences: bridge-probe.LICENSES.txt "] });
    facts["shipped"]["assets/bridge-probe.ts.worker-dxh01.js"] = json!("cc");
    assert_eq!(banners(&facts).unwrap(), vec!["bridge-probe.ts.worker.js bridge-probe.LICENSES.txt"]);
    facts["outputs"]["bridge-probe.ts.worker.js"]["legalComments"] = json!([BANNER]);
    assert!(banners(&facts).unwrap().is_empty());
}

#[test]
fn the_licences_file_covers_each_bundled_package() {
    assert_eq!(
        lacking(&with_file(&[RIGHT])).unwrap(),
        uncovered(&["left@1.0.0"])
    );
    assert_eq!(
        lacking(&with_file(&[])).unwrap(),
        uncovered(&["left@1.0.0", "right@2.0.0"])
    );
    // Another version's section is not this one's.
    let other = ("left@1.0.01", LEFT.1, LEFT.2);
    assert_eq!(
        lacking(&with_file(&[other, RIGHT])).unwrap(),
        uncovered(&["left@1.0.0"])
    );
    // Nor is one under another licence id.
    let relabelled = (RIGHT.0, "MIT", RIGHT.2);
    assert_eq!(
        lacking(&with_file(&[LEFT, relabelled])).unwrap(),
        uncovered(&["right@2.0.0"])
    );
    // One of right's two files is missing.
    let partial = (RIGHT.0, RIGHT.1, "MIT License\nCopyright A");
    assert_eq!(
        lacking(&with_file(&[LEFT, partial])).unwrap(),
        uncovered(&["right@2.0.0"])
    );
    // The missing file's text is there, in another package's section.
    let elsewhere = (LEFT.0, LEFT.1, "MIT License\nCopyright A\n\nNOTICE B");
    for sections in [[elsewhere, partial], [partial, elsewhere]] {
        assert_eq!(
            lacking(&with_file(&sections)).unwrap(),
            uncovered(&["right@2.0.0"])
        );
    }
    // Names and texts with no section of their own cover nothing.
    let mut facts = bundling();
    facts["outputs"]["bridge-probe.LICENSES.txt"]["text"] =
        json!("left@1.0.0, right@2.0.0\nMIT License\nCopyright A\nNOTICE B\n");
    assert_eq!(
        lacking(&facts).unwrap(),
        uncovered(&["left@1.0.0", "right@2.0.0"])
    );
}

#[test]
fn a_bridge_that_bundles_packages_emits_its_licences_file() {
    let mut facts = bundling();
    // Neither declared nor built, as before bridges carried notices, so no
    // other rule asks for it.
    facts["manifest"]["probe"]["files"] = json!(["bridge-probe.js"]);
    facts["outputs"]
        .as_object_mut()
        .unwrap()
        .remove("bridge-probe.LICENSES.txt");
    facts["shipped"] = json!({ "assets/bridge-probe-dxh01.js": "aa" });
    assert_eq!(
        lacking(&facts).unwrap(),
        vec!["bridge-probe.LICENSES.txt -"]
    );
    // The banner names a file the build does not ship either.
    assert_eq!(
        banners(&facts).unwrap(),
        vec!["bridge-probe.js /licenses/bridge-probe.LICENSES.txt"]
    );
}

#[test]
fn a_bridge_that_bundles_nothing_needs_no_banner_or_file() {
    let mut facts = bundling();
    facts["manifest"]["probe"]["files"] = json!(["bridge-probe.js"]);
    facts["outputs"] = json!({ "bridge-probe.js": { "sha256": "aa" } });
    facts["notices"]["probe"] = json!({});
    facts["shipped"] = json!({ "assets/bridge-probe-dxh01.js": "aa" });
    assert_eq!(lacking(&facts).unwrap(), Vec::<String>::new());
}

/// The build writes LF, and trims as JavaScript does.
#[test]
fn a_text_is_compared_as_the_build_writes_it() {
    let mut facts = with_file(&[("left@1.0.0", "MIT", "src/*.js, then */\nend")]);
    // JavaScript's `trim` takes a byte order mark off; Rust's does not.
    facts["notices"]["probe"] = json!({ "left@1.0.0": {
        "licence": "MIT", "texts": ["\u{feff}\r\nsrc/*.js, then */\r\nend\r\n"]
    } });
    assert_eq!(lacking(&facts).unwrap(), Vec::<String>::new());
}

#[test]
fn a_package_with_no_licence_text_or_id_cannot_be_covered() {
    let lacking_bare = vec!["bridge-probe.js bare@1.0.0".to_owned()];
    for texts in [json!([]), json!(["  \n"]), json!(["\u{feff}"])] {
        let mut facts = bundling();
        facts["notices"]["probe"]["bare@1.0.0"] = json!({ "licence": "MIT", "texts": texts });
        assert_eq!(lacking(&facts).unwrap(), lacking_bare);
    }
    for bare in [
        json!({ "texts": ["MIT"] }),
        json!({ "licence": "", "texts": ["MIT"] }),
    ] {
        let mut facts = bundling();
        facts["notices"]["probe"]["bare@1.0.0"] = bare;
        assert_eq!(lacking(&facts).unwrap(), lacking_bare);
    }
}

/// A licence or notice text may hold the very line that heads a section.
#[test]
fn a_text_that_holds_a_divider_line_is_not_cut_there() {
    let text = format!("Part one\n{DIVIDER}\nPart two\n\n{DIVIDER}\nPart three");
    let mut facts = with_file(&[("left@1.0.0", "MIT", &text)]);
    facts["notices"]["probe"] = json!({ "left@1.0.0": { "licence": "MIT", "texts": [text] } });
    assert_eq!(lacking(&facts).unwrap(), Vec::<String>::new());
}

/// A bridge the reader listed no packages for would pass over nothing.
#[test]
fn every_declared_bridge_has_its_packages_listed() {
    let mut facts = bundling();
    facts["notices"] = json!({});
    assert_eq!(lacking(&facts).unwrap(), vec!["probe -"]);
}

/// A fact the reader renames cannot drop out of the check unseen.
#[test]
fn a_package_s_facts_that_are_not_the_reader_s_shape_are_an_error() {
    for bare in [
        json!(["MIT"]),
        json!({ "licence": "MIT" }),
        json!({ "texts": [], "license": "MIT" }),
    ] {
        let mut facts = bundling();
        facts["notices"]["probe"]["bare@1.0.0"] = bare;
        assert!(found(&facts).is_err());
    }
}
