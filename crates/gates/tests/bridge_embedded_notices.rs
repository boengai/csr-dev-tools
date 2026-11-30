//! The notices of code that a bundled package holds from elsewhere
//! (docs/quality/gates.md → "Engine bridges" → "Notices"), as `DOMPurify`'s dist
//! holds Babel's regenerator helpers. No package.json names such code: its
//! legal comment does, and the bridges package's `embedded-licences.json` gives
//! its licence id and text. `bridge_notices.rs` holds the rest of the rule.

use gates::bridge_outputs::{Facts, check_bridges};
use serde_json::{Value, json};

/// The line between a licences file's sections, as the build writes it.
const DIVIDER: &str =
    "================================================================================";

/// The banner, as the reader gives a legal comment: without its delimiters.
const BANNER: &str = "! Licences: bridge-probe.LICENSES.txt ";

/// The code's legal comment, as `DOMPurify`'s names the helpers.
const HELPER_COMMENT: &str = "! helper -- Copyright (c) 2014-present, Helper Co. -- license (MIT): https://example.com/LICENSE ";
const HELPER_TEXT: &str = "MIT License\nCopyright Helper Co.";

/// `(heading, licence id, text)` of a section.
type Section<'a> = (&'a str, &'a str, &'a str);

const LEFT: Section = ("left@1.0.0", "MIT", "MIT License\nCopyright A");
/// The code's section, headed so that no package's `<name>@<version>` can be it.
const HELPER: Section = ("helper (inside a bundled package)", "MIT", HELPER_TEXT);

fn licences_file(sections: &[Section]) -> String {
    let sections: Vec<String> = sections
        .iter()
        .map(|(heading, licence, text)| {
            format!("\n{DIVIDER}\n{heading}\nLicence: {licence}\n{DIVIDER}\n\n{text}\n")
        })
        .collect();
    format!(
        "Licences of the packages that bridge-probe.js bundles.\n{}",
        sections.concat()
    )
}

/// A bridge that bundles `left`, whose module holds the helper's comment, with
/// the helper in the table and a licences file of `sections`.
fn embedding(sections: &[Section]) -> Value {
    json!({
        "manifest": { "probe": {
            "entry": "src/probe.ts",
            "files": ["bridge-probe.js", "bridge-probe.LICENSES.txt"]
        } },
        "dependencies": [],
        "sources": { "src/probe.ts": {} },
        "symlinks": [],
        "outputs": {
            "bridge-probe.js": { "sha256": "aa", "legalComments": [BANNER, HELPER_COMMENT] },
            "bridge-probe.LICENSES.txt": { "sha256": "bb", "text": licences_file(sections) }
        },
        "notices": { "probe": {
            "left@1.0.0": { "licence": "MIT", "texts": ["MIT License\nCopyright A"] }
        } },
        "embedded": { "helper": { "licence": "MIT", "text": HELPER_TEXT } },
        "shipped": {
            "assets/bridge-probe-dxh01.js": "aa",
            "assets/bridge-probe.LICENSES.txt": "bb"
        }
    })
}

/// What each `bridge-licence` finding is at, and the first thing its message
/// quotes. Any other finding is listed whole, so no expected list matches it.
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

fn lacks(at: &str) -> Vec<String> {
    vec![format!("{at} helper")]
}
const FILE: &str = "bridge-probe.LICENSES.txt";
const MODULE: &str = "bridge-probe.js";

#[test]
fn code_a_package_holds_from_elsewhere_has_a_section_of_its_own() {
    assert_eq!(
        lacking(&embedding(&[LEFT, HELPER])).unwrap(),
        Vec::<String>::new()
    );
    assert_eq!(lacking(&embedding(&[LEFT])).unwrap(), lacks(FILE));
    // Its text after a package's, in that package's section, is not it.
    let inside_left = (
        LEFT.0,
        LEFT.1,
        "MIT License\nCopyright A\n\nMIT License\nCopyright Helper Co.",
    );
    assert_eq!(lacking(&embedding(&[inside_left])).unwrap(), lacks(FILE));
    // Nor is it under another licence id.
    let relabelled = (HELPER.0, "ISC", HELPER.2);
    assert_eq!(
        lacking(&embedding(&[LEFT, relabelled])).unwrap(),
        lacks(FILE)
    );
    // The table's text is compared as the build writes it.
    let mut facts = embedding(&[LEFT, HELPER]);
    facts["embedded"]["helper"]["text"] = json!("\u{feff}MIT License\r\nCopyright Helper Co.\r\n");
    assert_eq!(lacking(&facts).unwrap(), Vec::<String>::new());
}

/// A comment that leads with no bundled package must have an entry in the
/// table, or no notice is known for it.
#[test]
fn a_legal_comment_for_code_of_no_bundled_package_needs_an_entry() {
    let mut facts = embedding(&[LEFT, HELPER]);
    facts["embedded"] = json!({});
    assert_eq!(lacking(&facts).unwrap(), lacks(MODULE));
    for bare in [
        json!({ "licence": "MIT", "text": "  \n" }),
        json!({ "licence": "", "text": HELPER_TEXT }),
    ] {
        let mut facts = embedding(&[LEFT, HELPER]);
        facts["embedded"]["helper"] = bare;
        assert_eq!(lacking(&facts).unwrap(), lacks(MODULE));
    }
    // A name that only starts with a tag's is no tag.
    let mut facts = embedding(&[LEFT]);
    facts["outputs"][MODULE]["legalComments"] =
        json!([BANNER, "! @licensed-helper (c) Helper Co. "]);
    assert_eq!(
        lacking(&facts).unwrap(),
        vec![format!("{MODULE} @licensed-helper")]
    );
}

/// A package's own header is covered by its section, whatever its case. A
/// banner is the banner rule's, and a comment that names no licence or
/// copyright, or opens with no name, asks for nothing.
#[test]
fn a_bundled_package_s_own_legal_comment_asks_for_nothing_more() {
    let mut facts = embedding(&[LEFT]);
    facts["outputs"][MODULE]["legalComments"] = json!([
        BANNER,
        "! @license Left 1.0.0 | (c) A | Released under the MIT license ",
        "! @license left's own header | (c) its authors ",
        "!\n * @preserve LEFT -- Copyright A\n ",
        "! Licences: bridge-other.LICENSES.txt ",
        // A tag with no name after it.
        "! @license (c) 2020 its authors ",
        "! @license: see the licences file ",
        "! keep this comment ",
    ]);
    facts["embedded"] = json!({});
    assert_eq!(lacking(&facts).unwrap(), Vec::<String>::new());
}

/// A table entry that is not the reader's shape is an error.
#[test]
fn an_embedded_entry_that_is_not_the_reader_s_shape_is_an_error() {
    for bare in [
        json!("MIT"),
        json!({ "licence": "MIT" }),
        json!({ "text": "MIT" }),
        json!({ "licence": "MIT", "text": "MIT", "source": "x" }),
    ] {
        let mut facts = embedding(&[LEFT, HELPER]);
        facts["embedded"]["helper"] = bare;
        assert!(Facts::from_json(&facts.to_string()).is_err());
    }
}
