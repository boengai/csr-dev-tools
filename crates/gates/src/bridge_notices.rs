//! The licence notices of the Engine bridges, part of the bridge output check
//! (`docs/quality/gates.md` → "Engine bridges" → "Notices"). The licence
//! check judges whether a package's licence is allowed. This judges whether
//! what ships carries it.

use std::collections::BTreeSet;

use crate::Finding;
use crate::bridge_facts::{Bundled, Facts, Packages};
use crate::bridge_files::{licences_file, licences_path, worker_entry, worker_of_key};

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
        let worker = worker_of_key(name);
        let module = worker.map_or_else(|| format!("bridge-{name}.js"), worker_entry);
        // A module that is missing is `bridge-files`' to report.
        let Some(output) = facts.outputs.get(&module) else {
            continue;
        };
        if packages.is_empty() {
            continue;
        }
        if worker.is_some() {
            // The worker's folder holds `entry.js` alone, so no licences file
            // could ship beside what it bundles.
            let message = format!(
                "bundles {}: a worker's folder holds its entry.js alone, so their notices could not ship",
                packages.keys().cloned().collect::<Vec<_>>().join(", ")
            );
            report(&module, message);
            continue;
        }
        let file = licences_file(name);
        let banner = format!("! Licences: {}", licences_path(name));
        if !output.legal_comments.iter().any(|c| c.trim() == banner) {
            let message = format!("has no banner naming its licences file: `/*{banner} */`");
            report(&module, message);
        }
        let held = facts.outputs.get(&file).and_then(|o| o.text.as_deref());
        if held.is_none() {
            let message =
                format!("was not emitted: it holds the notices of the packages {module} bundles");
            report(&file, message);
        }
        for (package, bundled) in packages.iter().filter(|(_, bundled)| !bundled.optional) {
            cover(name, package, bundled, held, &mut report);
        }
        check_embedded(facts, packages, name, held, &mut report);
    }
    findings
}

/// Whether the licences file of bridge `name`, `held`, carries the notice of
/// `package`, which it bundles.
fn cover(
    name: &str,
    package: &str,
    bundled: &Bundled,
    held: Option<&str>,
    report: &mut impl FnMut(&str, String),
) {
    let module = format!("bridge-{name}.js");
    let texts: Vec<String> = bundled.texts.iter().map(|text| as_written(text)).collect();
    if texts.is_empty() || texts.iter().any(String::is_empty) {
        let message = format!(
            "bundles `{package}`, which has no licence or notice text to carry: it is not installed, holds no such file, or holds an empty one"
        );
        report(&module, message);
        return;
    }
    let Some(licence) = bundled.licence.as_deref().filter(|id| !id.is_empty()) else {
        let message = format!("bundles `{package}`, whose package.json names no `license`");
        report(&module, message);
        return;
    };
    let Some(held) = held else {
        return;
    };
    if !held.contains(&section(package, licence, &texts)) {
        let message = format!(
            "does not cover `{package}`: it needs a section headed by that name and `Licence: {licence}`, followed by each of its licence and notice files"
        );
        report(&licences_file(name), message);
    }
}

/// Code that a package holds from elsewhere, such as the Babel helpers in
/// `DOMPurify`'s dist, is no package of its own, so no package's section covers
/// it. Its legal comment in the module names it, and the bridges package's
/// table gives its notice, which the licences file must hold. An optional
/// dependency or peer is no package the check asks for, but its own legal
/// comment in the module shows that it was bundled, so its section is wanted.
fn check_embedded(
    facts: &Facts,
    packages: &Packages,
    name: &str,
    held: Option<&str>,
    report: &mut impl FnMut(&str, String),
) {
    let module = format!("bridge-{name}.js");
    let file = licences_file(name);
    let Some(output) = facts.outputs.get(&module) else {
        return;
    };
    let bundled: BTreeSet<String> = packages
        .iter()
        .filter(|(_, bundled)| !bundled.optional)
        .map(|(package, _)| package_name(package).to_lowercase())
        .collect();
    let mut judged = BTreeSet::new();
    for comment in &output.legal_comments {
        let Some((lead, version)) = lead_of(comment) else {
            continue;
        };
        if bundled.contains(&lead.to_lowercase()) || !judged.insert((lead, version)) {
            continue;
        }
        // A header that gives a version names that one: the other versions of
        // the name that are installed were not bundled.
        let optional: Vec<_> = packages
            .iter()
            .filter(|(package, bundled)| {
                bundled.optional
                    && package_name(package).eq_ignore_ascii_case(lead)
                    && version.is_none_or(|version| package_version(package) == Some(version))
            })
            .collect();
        if !optional.is_empty() {
            for (package, bundled) in optional {
                cover(name, package, bundled, held, report);
            }
            continue;
        }
        let entry = facts
            .embedded
            .get(lead)
            .filter(|entry| !entry.licence.is_empty() && !as_written(&entry.text).is_empty());
        let Some(entry) = entry else {
            let message = format!(
                "holds a legal comment for `{lead}`, which is no package it bundles and has no licence id and text in the bridges package's {EMBEDDED_TABLE}"
            );
            report(&module, message);
            continue;
        };
        let Some(held) = held else {
            continue;
        };
        let heading = embedded_heading(lead);
        if !held.contains(&section(
            &heading,
            &entry.licence,
            &[as_written(&entry.text)],
        )) {
            let message = format!(
                "does not cover `{lead}`: it needs a section headed by `{heading}` and `Licence: {}`, followed by its text from {EMBEDDED_TABLE}",
                entry.licence
            );
            report(&file, message);
        }
    }
}

/// The table, in the bridges package, of code that packages hold from elsewhere.
const EMBEDDED_TABLE: &str = "embedded-licences.json";

/// The heading of such code's section. It holds a space, so no package's
/// `<name>@<version>` can be it.
fn embedded_heading(name: &str) -> String {
    format!("{name} (inside a bundled package)")
}

/// A package's name, without the `@<version>` the reader keys it by.
fn package_name(package: &str) -> &str {
    match package.rsplit_once('@') {
        Some((name, _)) if !name.is_empty() => name,
        _ => package,
    }
}

/// A package's version, as the reader keys it: after the last `@`.
fn package_version(package: &str) -> Option<&str> {
    match package.rsplit_once('@') {
        Some((name, version)) if !name.is_empty() => Some(version),
        _ => None,
    }
}

/// The name a legal comment that speaks of a licence or a copyright opens
/// with, after any `!` and any `@license` or `@preserve` tag: `DOMPurify` in
/// `! @license DOMPurify 3.4.16 | …`, `regenerator-runtime` in
/// `! regenerator-runtime -- Copyright … -- license (MIT): …`. A legal comment
/// is one a minifier keeps: it opens with `!`, or holds `@license` or
/// `@preserve`. None for any other comment, one that opens with no name, such
/// as `(c) …` or `Copyright …`, whose next word is a year or a holder, a
/// banner, this bridge's or not, which the banner rule judges, or a standalone
/// SPDX tag (`SPDX-License-Identifier: MIT`), which names a licence and not the
/// code under it. `build.ts` reads it the same way (`lead-name.ts`).
///
/// With the name, the version the comment gives straight after it, if it does:
/// `3.4.16` in `@license DOMPurify 3.4.16 | …`, and in `DOMPurify v3.4.16, …`.
fn lead_of(comment: &str) -> Option<(&str, Option<&str>)> {
    let legal =
        comment.starts_with('!') || comment.contains("@license") || comment.contains("@preserve");
    if !legal {
        return None;
    }
    let body = comment.strip_prefix('!').unwrap_or(comment);
    let lower = body.to_lowercase();
    let speaks = ["licence", "license", "copyright", "(c)"]
        .iter()
        .any(|word| lower.contains(word));
    if !speaks {
        return None;
    }
    let mut rest = skip_stars(body);
    if rest.starts_with("Licences:") {
        return None;
    }
    // One tag, as a word of its own.
    for tag in ["@license", "@preserve"] {
        let after = rest
            .get(..tag.len())
            .filter(|head| head.eq_ignore_ascii_case(tag))
            .and_then(|_| rest.get(tag.len()..));
        if let Some(after) = after.filter(|after| !after.starts_with(is_name_char)) {
            rest = skip_stars(after);
            break;
        }
    }
    let end = rest.find(|c: char| !is_name_char(c)).unwrap_or(rest.len());
    let name = rest
        .get(..end)
        .filter(|name| !name.is_empty() && !name.eq_ignore_ascii_case("copyright"))?;
    let tagged = name
        .get(..5)
        .is_some_and(|head| head.eq_ignore_ascii_case("spdx-"));
    (!tagged).then(|| (name, version_after(rest.get(end..).unwrap_or_default())))
}

/// The version a comment gives after a name: its next word, when that opens with
/// a digit, after any `v`, and without the punctuation that ends it.
fn version_after(text: &str) -> Option<&str> {
    let word = text.split_whitespace().next()?;
    let word = word
        .strip_prefix(['v', 'V'])
        .filter(|rest| rest.starts_with(|c: char| c.is_ascii_digit()))
        .unwrap_or(word);
    let word = word.trim_end_matches([',', ';', ':', '|']);
    word.starts_with(|c: char| c.is_ascii_digit())
        .then_some(word)
}

/// `text` from its first character that is no space and no `*`.
fn skip_stars(text: &str) -> &str {
    text.trim_start_matches(|c: char| c.is_whitespace() || c == '*')
}

/// Whether `c` may be in a name a legal comment opens with.
fn is_name_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || "@._/-".contains(c)
}

/// A package's section as a licences file must hold it: its heading, then its
/// texts, in their files' name order, with a blank line between them. It is
/// matched whole, and the file is never cut at a divider, since a text may hold
/// that line too.
fn section(package: &str, licence: &str, texts: &[String]) -> String {
    let heading = format!("\n{DIVIDER}\n{package}\nLicence: {licence}\n{DIVIDER}\n");
    format!("{heading}\n{}\n", texts.join("\n\n"))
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
