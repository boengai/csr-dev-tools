//! The bridge output check (ADR-0033 §3, `docs/quality/gates.md` → "Engine
//! bridges"). A bridge is one self-contained ES module, so its output may load
//! nothing by a name of its own: dx hashes only the files `asset!()` names, and
//! rewrites no URL inside them.

use std::collections::BTreeSet;

use crate::Finding;
pub use crate::bridge_facts::Facts;
use crate::bridge_facts::Loads;
use crate::bridge_files::{bridge_of, is_bridge_name, shipped_from};

/// The bridges whose output may hold a computed `import()`, one per entry, each
/// with the URL it reaches (ADR-0033 §3 names these two). Each entry allows one.
pub const COMPUTED_IMPORTS: [(&str, &str); 2] = [
    (
        "monaco",
        "Monaco's diff module, at the URL its asset!() gives",
    ),
    (
        "pdfjs",
        "pdf.js's fallback worker, at the workerSrc URL its asset!() gives",
    ),
];

const MANIFEST: &str = "bridges.json";

/// Every rule over the facts. `computed` is the allow-list, [`COMPUTED_IMPORTS`]
/// but for the tests.
pub fn check_bridges(facts: &Facts, computed: &[(&str, &str)]) -> Vec<Finding> {
    let mut findings = check_manifest(facts);
    findings.extend(check_files(facts));
    for (file, output) in &facts.outputs {
        findings.extend(check_self_contained(file, &output.loads));
    }
    findings.extend(check_computed(facts, computed));
    findings.extend(check_notices(facts));
    findings.extend(check_shipped(facts));
    findings.extend(check_sources(facts));
    findings.extend(check_symlinks(facts));
    findings
}

fn finding(rule: &'static str, at: &str, message: impl Into<String>) -> Finding {
    Finding::new(rule, at, 0, message)
}

fn check_manifest(facts: &Facts) -> Vec<Finding> {
    let mut findings = Vec::new();
    let mut report = |at: &str, message: String| {
        findings.push(finding("bridge-manifest", at, message));
    };
    if facts.manifest.is_empty() {
        report(MANIFEST, "declares no bridge, so nothing is checked".into());
    }
    for (name, bridge) in &facts.manifest {
        if !is_bridge_name(name) {
            report(name, "is not a kebab-case bridge name".into());
        }
        let module = format!("bridge-{name}.js");
        if !bridge.files.contains(&module) {
            report(name, format!("does not declare its module, {module}"));
        }
        for file in &bridge.files {
            if bridge_of(file) != Some(name.as_str()) {
                report(
                    file,
                    format!("is not named bridge-{name}.<ext> or bridge-{name}.<part>.<ext>"),
                );
            }
        }
    }
    findings
}

/// The build writes exactly the files the manifest declares.
fn check_files(facts: &Facts) -> Vec<Finding> {
    let declared: BTreeSet<&String> = facts
        .manifest
        .values()
        .flat_map(|bridge| &bridge.files)
        .collect();
    let missing = declared
        .iter()
        .filter(|file| !facts.outputs.contains_key(**file))
        .map(|file| {
            finding(
                "bridge-files",
                file,
                "is declared, but the build did not emit it",
            )
        });
    let extra = facts
        .outputs
        .keys()
        .filter(|file| !declared.contains(file))
        .map(|file| {
            finding(
                "bridge-files",
                file,
                "was emitted, but no bridge declares it",
            )
        });
    missing.chain(extra).collect()
}

fn check_self_contained(file: &str, loads: &Loads) -> Vec<Finding> {
    [
        (&loads.imports, "has a static import of"),
        (&loads.reexports, "re-exports from"),
        (&loads.fixed_imports, "has an import() of the fixed string"),
        (&loads.meta_urls, "has a new URL(…, import.meta.url) of"),
    ]
    .into_iter()
    .flat_map(|(specifiers, what)| {
        specifiers.iter().map(move |specifier| {
            let message = format!("{what} `{specifier}`: a bridge's URLs come from Rust");
            finding("bridge-output", file, message)
        })
    })
    .collect()
}

/// A computed `import()` is allowed only to a bridge on the allow-list, as many
/// times as the list names it.
fn check_computed(facts: &Facts, computed: &[(&str, &str)]) -> Vec<Finding> {
    let mut findings = Vec::new();
    for (name, bridge) in &facts.manifest {
        let allowed = computed.iter().filter(|(listed, _)| listed == name).count();
        let found: Vec<(&String, &String)> = bridge
            .files
            .iter()
            .filter_map(|file| Some((file, facts.outputs.get(file)?)))
            .flat_map(|(file, output)| {
                output
                    .loads
                    .computed_imports
                    .iter()
                    .map(move |text| (file, text))
            })
            .collect();
        if found.len() <= allowed {
            continue;
        }
        let written: Vec<&str> = found.iter().map(|(_, text)| text.as_str()).collect();
        let message = format!(
            "{} computed import() ({}), where the allow-list gives `{name}` {allowed}",
            found.len(),
            written.join(", ")
        );
        // With none allowed, the file names the place; past that, only the bridge does.
        let at = match found.first() {
            Some((file, _)) if allowed == 0 => file.as_str(),
            _ => name.as_str(),
        };
        findings.push(finding("bridge-output", at, message));
    }
    findings
}

/// Each bridge's module is a redistributed copy of the packages it bundles, so
/// it carries their notices: MIT asks for its notice in every copy, and
/// Apache-2.0 for a copy of the licence and the package's notices.
fn check_notices(facts: &Facts) -> Vec<Finding> {
    let mut findings = Vec::new();
    for name in facts.manifest.keys() {
        let Some(packages) = facts.notices.get(name) else {
            let message = "has no list of the packages it bundles, so no notice was judged";
            findings.push(finding("bridge-licence", name, message));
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
            findings.push(finding("bridge-licence", &module, message));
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
        .trim()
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

/// What was parsed is what ships: dx copies each output under a hashed name,
/// unchanged, and nothing else ships under a bridge's name.
fn check_shipped(facts: &Facts) -> Vec<Finding> {
    let mut findings = Vec::new();
    let mut shipped = BTreeSet::new();
    for (path, sha256) in &facts.shipped {
        if !path.starts_with("assets/bridge-") {
            continue;
        }
        let output = shipped_from(path).and_then(|name| Some((facts.outputs.get(&name)?, name)));
        let message = match output {
            Some((output, name)) => {
                shipped.insert(name);
                (output.sha256 != *sha256).then_some(
                    "does not hold the bytes the bridge build wrote: its asset!() must turn dx's minifier off",
                )
            }
            None => Some("is named as a bridge's file, but the bridge build wrote none like it"),
        };
        findings.extend(message.map(|message| finding("bridge-shipped", path, message)));
    }
    findings.extend(
        facts
            .outputs
            .keys()
            .filter(|file| !shipped.contains(*file))
            .map(|file| {
                let message = "is not in the Dioxus build: `platform` needs its asset!()";
                finding("bridge-shipped", file, message)
            }),
    );
    findings
}

/// The licence check judges the bridges package's `dependencies` (and what they
/// pull in), so a bridge's own code may bundle nothing else: Node would find
/// React's packages in the root `node_modules` too.
fn check_sources(facts: &Facts) -> Vec<Finding> {
    let mut findings = Vec::new();
    for (name, bridge) in &facts.manifest {
        let entry = bridge.entry.trim_start_matches("./");
        if !stays_inside("", entry) || !facts.sources.contains_key(entry) {
            let message = format!(
                "`{name}`'s entry `{}` is not a source file of the bridges package",
                bridge.entry
            );
            findings.push(finding("bridge-source", MANIFEST, message));
        }
    }
    for (file, loads) in &facts.sources {
        let dir = file.rsplit_once('/').map_or("", |(dir, _)| dir);
        let specifiers = [
            &loads.imports,
            &loads.reexports,
            &loads.fixed_imports,
            &loads.meta_urls,
        ];
        for specifier in specifiers.into_iter().flatten() {
            let relative = specifier.starts_with("./") || specifier.starts_with("../");
            let held = if relative {
                stays_inside(dir, specifier)
            } else {
                facts
                    .dependencies
                    .iter()
                    .any(|name| name == package_of(specifier))
            };
            if !held {
                let message = format!(
                    "imports `{specifier}`, which is neither a file of the bridges package nor one of its `dependencies`"
                );
                findings.push(finding("bridge-source", file, message));
            }
        }
        findings.extend(loads.expansions.iter().map(|written| {
            let message = format!(
                "bundles files by `{written}`, which leaves no import to check: use a static `import`, or an `import()` of a URL that Rust hands in"
            );
            finding("bridge-source", file, message)
        }));
    }
    findings
}

/// [`stays_inside`] judges a path as it is spelled, and Vite follows a link: an
/// import through one bundles a file that is not the package's own, and that
/// nothing here reads.
fn check_symlinks(facts: &Facts) -> Vec<Finding> {
    facts
        .symlinks
        .iter()
        .map(|path| {
            let message = "is a symlink: Vite bundles what it leads to, which no rule reads, so the bridges package may hold none";
            finding("bridge-source", path, message)
        })
        .collect()
}

/// Whether `path`, from `dir` in the bridges package, stays among its own files.
fn stays_inside(dir: &str, path: &str) -> bool {
    let mut depth = dir.split('/').filter(|part| !part.is_empty()).count();
    !path.starts_with('/')
        && path.split('/').all(|part| match part {
            "node_modules" => false,
            ".." => depth.checked_sub(1).map(|up| depth = up).is_some(),
            "." | "" => true,
            _ => {
                depth += 1;
                true
            }
        })
}

/// The package a bare specifier names: `@scope/name` or `name`.
fn package_of(specifier: &str) -> &str {
    let parts = if specifier.starts_with('@') { 2 } else { 1 };
    specifier
        .match_indices('/')
        .nth(parts - 1)
        .and_then(|(end, _)| specifier.get(..end))
        .unwrap_or(specifier)
}
