//! The licence notices of the Engine bridges, part of the bridge output check
//! (`docs/quality/gates.md` → "Engine bridges" → "Notices"). The licence
//! check judges whether a package's licence is allowed. This judges whether
//! what ships carries it.

use crate::Finding;
use crate::bridge_facts::Facts;

const RULE: &str = "bridge-licence";

/// Each bridge's module is a redistributed copy of the packages it bundles, so
/// it carries their notices: MIT asks for its notice in every copy, and
/// Apache-2.0 for a copy of the licence and the package's notices.
pub(crate) fn check_notices(facts: &Facts) -> Vec<Finding> {
    let mut findings = Vec::new();
    for name in facts.manifest.keys() {
        let Some(packages) = facts.notices.get(name) else {
            let message = "has no list of the packages it bundles, so no notice was judged";
            findings.push(Finding::new(RULE, name, 0, message));
            continue;
        };
        let module = format!("bridge-{name}.js");
        // A module that is missing is `bridge-files`' to report.
        let Some(output) = facts.outputs.get(&module) else {
            continue;
        };
        for (package, texts) in packages {
            let texts: Vec<String> = texts.iter().map(|text| in_a_comment(text)).collect();
            let message = if texts.is_empty() || texts.iter().any(String::is_empty) {
                format!(
                    "bundles `{package}`, which has no licence or notice text to carry: it is not installed, holds no such file, or holds an empty one"
                )
            } else if texts
                .iter()
                .all(|text| carries(&output.legal_comments, package, text))
            {
                continue;
            } else {
                format!(
                    "does not carry the notice of `{package}`: a `/*! … */` comment must name it and hold each of its licence and notice files"
                )
            };
            findings.push(Finding::new(RULE, &module, 0, message));
        }
    }
    findings
}

/// A licence file's text as the build writes it into a comment: with LF line
/// endings, and `*/` spaced out, since it would end the comment.
fn in_a_comment(text: &str) -> String {
    text.replace("\r\n", "\n")
        .replace('\r', "\n")
        .replace("*/", "* /")
        // As JavaScript's `trim` does, which takes a byte order mark off too.
        .trim_matches(|c: char| c.is_whitespace() || c == '\u{feff}')
        .to_owned()
}

/// Whether one comment both names `package` and holds `text`. The name stands
/// alone, so `a@1.0.1` is not found in `a@1.0.10`.
fn carries(comments: &[String], package: &str, text: &str) -> bool {
    comments.iter().any(|comment| {
        comment.contains(text)
            && comment
                .split(|c: char| c.is_whitespace() || c == ',')
                .any(|word| word == package)
    })
}
