//! What a bridge file's licence banner names (docs/quality/gates.md → "Engine
//! bridges" → "Notices"): a path of the build, from the site's root, under
//! `licenses/`. The module is in `assets/` and the licences file in `licenses/`,
//! so the file's name alone points at nothing.

use gates::bridge_outputs::{Facts, check_bridges};
use serde_json::{Value, json};

const BANNER: &str = "! Licences: /licenses/bridge-probe.LICENSES.txt ";

/// A bridge that bundles nothing, so no other notice rule has a say, with a Monaco-style worker.
fn bridge(module: &Value, worker: &Value) -> Value {
    json!({
        "manifest": { "probe": {
            "entry": "src/probe.ts",
            "files": ["bridge-probe.js", "bridge-probe.LICENSES.txt", "bridge-probe.ts.worker.js"]
        } },
        "dependencies": [],
        "sources": { "src/probe.ts": {} },
        "symlinks": [],
        "outputs": {
            "bridge-probe.js": { "sha256": "aa", "legalComments": module },
            "bridge-probe.ts.worker.js": { "sha256": "cc", "legalComments": worker },
            "bridge-probe.LICENSES.txt": { "sha256": "bb", "text": "Licences" }
        },
        "notices": { "probe": {} },
        "embedded": {},
        "shipped": {
            "assets/bridge-probe-dxh01.js": "aa",
            "assets/bridge-probe.ts.worker-dxh01.js": "cc",
            "licenses/bridge-probe.LICENSES.txt": "bb"
        }
    })
}

/// Where each banner that names a path the build does not ship is, and the path.
fn unserved(facts: &Value) -> Result<Vec<String>, String> {
    let facts = Facts::from_json(&facts.to_string())?;
    Ok(check_bridges(&facts, &[])
        .iter()
        .filter(|finding| finding.message.starts_with("its banner names"))
        .map(|finding| {
            format!(
                "{} {}",
                finding.at,
                finding.message.split('`').nth(1).unwrap_or("-")
            )
        })
        .collect())
}

#[test]
fn a_banner_that_names_a_file_of_licenses_passes_in_a_module_and_in_a_worker() {
    assert_eq!(
        unserved(&bridge(&json!([BANNER]), &json!([BANNER]))).unwrap(),
        Vec::<String>::new()
    );
}

#[test]
fn a_banner_with_the_name_alone_points_at_nothing() {
    let old = json!(["! Licences: bridge-probe.LICENSES.txt "]);
    assert_eq!(
        unserved(&bridge(&old, &json!([BANNER]))).unwrap(),
        ["bridge-probe.js bridge-probe.LICENSES.txt"]
    );
    // A worker's file is held to it as the module is.
    assert_eq!(
        unserved(&bridge(&json!([BANNER]), &old)).unwrap(),
        ["bridge-probe.ts.worker.js bridge-probe.LICENSES.txt"]
    );
}

#[test]
fn a_banner_names_a_file_the_build_ships() {
    let other = json!(["! Licences: /licenses/bridge-other.LICENSES.txt "]);
    assert_eq!(
        unserved(&bridge(&other, &json!([BANNER]))).unwrap(),
        ["bridge-probe.js /licenses/bridge-other.LICENSES.txt"]
    );
}

/// `assets/` is cached as immutable, so a notice there would be kept for a year.
#[test]
fn a_banner_names_a_path_under_licenses_and_not_one_of_assets() {
    let assets = json!(["! Licences: /assets/bridge-probe-dxh01.js "]);
    assert_eq!(
        unserved(&bridge(&assets, &json!([BANNER]))).unwrap(),
        ["bridge-probe.js /assets/bridge-probe-dxh01.js"]
    );
}

#[test]
fn a_comment_that_only_mentions_a_path_is_no_banner() {
    let mention = json!(["! @license: see bridge-nowhere.LICENSES.txt, or not "]);
    assert_eq!(
        unserved(&bridge(&mention, &json!([]))).unwrap(),
        Vec::<String>::new()
    );
}
