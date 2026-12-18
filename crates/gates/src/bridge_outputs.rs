//! The bridge output check (ADR-0033 §3, `docs/quality/gates.md` → "Engine
//! bridges"). A bridge is one self-contained ES module, so its output may load
//! nothing by a name of its own: dx hashes only the files `asset!()` names, and
//! rewrites no URL inside them.

use std::collections::BTreeSet;

use crate::Finding;
use crate::bridge_banners::check_banner_paths;
pub use crate::bridge_facts::Facts;
use crate::bridge_facts::Loads;
use crate::bridge_files::{bridge_of, is_bridge_name, licences_file, worker_entry, worker_of_key};
use crate::bridge_notices::check_notices;
use crate::bridge_shipped::check_shipped;
use crate::worker_files::is_js_worker;

/// The output files that may hold a computed `import()`, one per entry, each
/// with the URL it reaches (ADR-0033 §3 names these three). Each entry allows
/// one in its own file, so a file with two has two entries, and an import in
/// another file of the same bridge is a finding.
pub const COMPUTED_IMPORTS: [(&str, &str); 3] = [
    (
        "bridge-monaco.js",
        "Monaco's diff module, at the URL its asset!() gives",
    ),
    (
        "bridge-pdfjs.js",
        "pdf.js's fallback worker, at the workerSrc URL its asset!() gives",
    ),
    (
        "bridge-pdfjs.worker.mjs",
        "pdf.js's decoder fallback: a JBIG2 or JPEG 2000 module at a wasmUrl that no asset!() gives, so it fails and those images are not drawn, as in React",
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
    findings.extend(check_banner_paths(facts));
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
        if let Some(worker) = worker_of_key(name) {
            check_worker_files(name, worker, &bridge.files, &mut report);
            continue;
        }
        let module = format!("bridge-{name}.js");
        if !bridge.files.contains(&module) {
            report(name, format!("does not declare its module, {module}"));
        }
        for file in &bridge.files {
            if bridge_of(file) != Some(name.as_str()) && *file != licences_file(name) {
                report(
                    file,
                    format!("is not named bridge-{name}.<ext> or bridge-{name}.<part>.<ext>"),
                );
            }
        }
    }
    findings
}

/// A JavaScript-built worker declares its `entry.js` and nothing else: its folder
/// holds that file alone (`worker_files::expected_files`), so a smaller or larger
/// output could not pass the byte check anyway. A Rust worker has no entry here:
/// its entry is the build's generated template, which imports its glue.
fn check_worker_files(
    key: &str,
    worker: &str,
    files: &[String],
    report: &mut impl FnMut(&str, String),
) {
    if !is_js_worker(worker) {
        report(
            key,
            format!(
                "`{worker}` is not a JavaScript worker: a Rust worker is built by build-workers.ts and has no entry in bridges.json, and no bridge is named `worker-…`"
            ),
        );
        return;
    }
    let entry = worker_entry(worker);
    if files != [entry.clone()] {
        report(key, format!("declares exactly its entry, {entry}"));
    }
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

pub(crate) fn check_self_contained(file: &str, loads: &Loads) -> Vec<Finding> {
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

/// A computed `import()` is allowed only in an output file on the allow-list,
/// as many times as the list names that file.
fn check_computed(facts: &Facts, computed: &[(&str, &str)]) -> Vec<Finding> {
    let mut findings = Vec::new();
    for bridge in facts.manifest.values() {
        for file in &bridge.files {
            let Some(output) = facts.outputs.get(file) else {
                continue;
            };
            let found = &output.loads.computed_imports;
            let allowed = computed.iter().filter(|(listed, _)| listed == file).count();
            if found.len() <= allowed {
                continue;
            }
            let message = format!(
                "{} computed import() ({}), where the allow-list gives `{file}` {allowed}",
                found.len(),
                found.join(", ")
            );
            findings.push(finding("bridge-output", file, message));
        }
    }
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
