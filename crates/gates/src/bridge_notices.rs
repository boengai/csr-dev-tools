//! The licence notices of the Engine bridges, part of the bridge output check
//! (`docs/quality/gates.md` → "Engine bridges" → "Notices"). The licence
//! check judges whether a package's licence is allowed. This judges whether
//! what ships carries it.

use crate::Finding;
use crate::bridge_facts::Facts;
use crate::bridge_files::licences_file;

const RULE: &str = "bridge-licence";

/// The line that opens and closes a section's heading in a licences file.
const DIVIDER: &str =
    "================================================================================";

/// Each bridge's module is a redistributed copy of the packages it bundles, so
/// their notices ship with it: MIT asks for its notice in every copy, and
/// Apache-2.0 for a copy of the licence and the package's notices. The licences
/// file beside the module holds them, and the module's banner names that file.
pub(crate) fn check_notices(facts: &Facts) -> Vec<Finding> {
    let mut findings = Vec::new();
    let mut report = |at: &str, message: String| {
        findings.push(Finding::new(RULE, at, 0, message));
    };
    for name in facts.manifest.keys() {
        let Some(packages) = facts.notices.get(name) else {
            let message = "has no list of the packages it bundles, so no notice was judged";
            report(name, message.into());
            continue;
        };
        let module = format!("bridge-{name}.js");
        // A module that is missing is `bridge-files`' to report.
        let Some(output) = facts.outputs.get(&module) else {
            continue;
        };
        if packages.is_empty() {
            continue;
        }
        let file = licences_file(name);
        let banner = format!("! Licences: {file}");
        if !output.legal_comments.iter().any(|c| c.trim() == banner) {
            let message =
                format!("has no banner naming its licences file: `/*! Licences: {file} */`");
            report(&module, message);
        }
        let held = facts.outputs.get(&file).and_then(|o| o.text.as_deref());
        if held.is_none() {
            let message =
                format!("was not emitted: it holds the notices of the packages {module} bundles");
            report(&file, message);
        }
        for (package, bundled) in packages {
            let texts: Vec<String> = bundled.texts.iter().map(|text| as_written(text)).collect();
            if texts.is_empty() || texts.iter().any(String::is_empty) {
                let message = format!(
                    "bundles `{package}`, which has no licence or notice text to carry: it is not installed, holds no such file, or holds an empty one"
                );
                report(&module, message);
                continue;
            }
            let Some(licence) = bundled.licence.as_deref().filter(|id| !id.is_empty()) else {
                let message = format!("bundles `{package}`, whose package.json names no `license`");
                report(&module, message);
                continue;
            };
            let Some(held) = held else {
                continue;
            };
            let covered = section(held, package, licence)
                .is_some_and(|section| texts.iter().all(|text| section.contains(text)));
            if !covered {
                let message = format!(
                    "does not cover `{package}`: it needs a section headed by that name and `Licence: {licence}`, which holds each of its licence and notice files"
                );
                report(&file, message);
            }
        }
    }
    findings
}

/// The body of the section a licences file heads with `package` and `licence`,
/// which runs to the next divider.
fn section<'a>(file: &'a str, package: &str, licence: &str) -> Option<&'a str> {
    let heading = format!("\n{DIVIDER}\n{package}\nLicence: {licence}\n{DIVIDER}\n");
    let (_, rest) = file.split_once(&heading)?;
    let next = format!("\n{DIVIDER}\n");
    Some(rest.split_once(&next).map_or(rest, |(body, _)| body))
}

/// A licence file's text as the build writes it: with LF line endings, and
/// trimmed.
fn as_written(text: &str) -> String {
    text.replace("\r\n", "\n")
        .replace('\r', "\n")
        // As JavaScript's `trim` does, which takes a byte order mark off too.
        .trim_matches(|c: char| c.is_whitespace() || c == '\u{feff}')
        .to_owned()
}
