//! What a legal comment names, for the embedded-notice rule (docs/quality/gates.md
//! → "Engine bridges" → "Notices"): a standalone SPDX tag names no code, and a
//! header that names an optional package's version asks for that version alone
//! (#358). `bridge_embedded_notices.rs` holds the rest of the rule.

use gates::bridge_outputs::{Facts, check_bridges};
use serde_json::{Value, json};

const DIVIDER: &str =
    "================================================================================";
const BANNER: &str = "! Licences: /licenses/bridge-probe.LICENSES.txt ";
const MODULE: &str = "bridge-probe.js";
const FILE: &str = "bridge-probe.LICENSES.txt";

/// A bridge that bundles `left` and finds `extra` in two versions, both optional.
/// The licences file holds `left`'s section and `extra@4.0.0`'s.
fn bridge(legal_comments: &Value) -> Value {
    let section = |heading: &str, text: &str| {
        format!("\n{DIVIDER}\n{heading}\nLicence: MIT\n{DIVIDER}\n\n{text}\n")
    };
    let file = format!(
        "Licences of the packages that bridge-probe.js bundles.\n{}{}",
        section("left@1.0.0", "Left licence"),
        section("extra@4.0.0", "Extra licence"),
    );
    json!({
        "manifest": { "probe": { "entry": "src/probe.ts", "files": [MODULE, FILE] } },
        "dependencies": [],
        "sources": { "src/probe.ts": {} },
        "symlinks": [],
        "outputs": {
            MODULE: { "sha256": "aa", "legalComments": legal_comments },
            FILE: { "sha256": "bb", "text": file }
        },
        "notices": { "probe": {
            "left@1.0.0": { "licence": "MIT", "texts": ["Left licence"] },
            // Bundled: the module's header names it.
            "extra@4.0.0": { "licence": "MIT", "texts": ["Extra licence"], "optional": true },
            // Installed beside it, and in no module: no licence file was kept.
            "extra@5.0.0": { "texts": [], "optional": true }
        } },
        "embedded": {},
        "shipped": {
            "assets/bridge-probe-dxh01.js": "aa",
            "licenses/bridge-probe.LICENSES.txt": "bb"
        }
    })
}

/// Where each `bridge-licence` finding is, and the first thing its message quotes.
fn lacking(facts: &Value) -> Result<Vec<String>, String> {
    let facts = Facts::from_json(&facts.to_string())?;
    Ok(check_bridges(&facts, &[])
        .iter()
        .map(|finding| match finding.rule {
            "bridge-licence" => {
                let quoted = finding.message.split('`').nth(1).unwrap_or("-");
                format!("{} {quoted}", finding.at)
            }
            _ => finding.to_string(),
        })
        .collect())
}

/// An SPDX tag names a licence, not the code under it, so no notice is wanted for
/// it, as for `Copyright` and `(c)`. `build.ts` reads it the same way.
#[test]
fn a_standalone_spdx_header_names_nothing() {
    let facts = bridge(&json!([
        BANNER,
        "! @license left 1.0.0 | (c) A ",
        "! @license extra 4.0.0 | (c) its authors ",
        "! SPDX-License-Identifier: MIT ",
        "!\n * spdx-license-identifier: Apache-2.0\n ",
        "! @license SPDX-License-Identifier: MIT ",
        "! SPDX-FileCopyrightText: 2016 Jed Watson ",
    ]));
    assert_eq!(lacking(&facts).unwrap(), Vec::<String>::new());
    // Code named before the tag is still named.
    let facts = bridge(&json!([
        BANNER,
        "! helper 1.0\n SPDX-License-Identifier: MIT "
    ]));
    assert_eq!(lacking(&facts).unwrap(), vec![format!("{MODULE} helper")]);
}

/// A header that gives a version asks for that version of an optional package,
/// not for each version of that name that is installed.
#[test]
fn a_header_names_the_version_of_an_optional_package_it_gives() {
    let comment = |text: &str| json!([BANNER, "! @license left 1.0.0 | (c) A ", text]);
    for named in [
        "! @license Extra 4.0.0 | (c) its authors ",
        "! extra v4.0.0 -- Copyright its authors ",
        "! @license extra 4.0.0, (c) its authors ",
    ] {
        assert_eq!(
            lacking(&bridge(&comment(named))).unwrap(),
            Vec::<String>::new()
        );
    }
    // The other version is the one it names: that one has nothing to carry.
    let facts = bridge(&comment("! @license Extra 5.0.0 | (c) its authors "));
    assert_eq!(
        lacking(&facts).unwrap(),
        vec![format!("{MODULE} extra@5.0.0")]
    );
    // A version no package of that name has is code no package covers.
    let facts = bridge(&comment("! @license Extra 6.0.0 | (c) its authors "));
    assert_eq!(lacking(&facts).unwrap(), vec![format!("{MODULE} Extra")]);
    // With no version, each of that name is asked for, as before.
    let facts = bridge(&comment("! @license Extra | (c) its authors "));
    assert_eq!(
        lacking(&facts).unwrap(),
        vec![format!("{MODULE} extra@5.0.0")]
    );
}
