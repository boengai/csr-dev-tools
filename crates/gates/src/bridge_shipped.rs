//! What the Dioxus build ships, part of the bridge output check
//! (`docs/quality/gates.md` → "Engine bridges"): each bridge output is in the
//! build with the bytes that were parsed, under the name `dx` gives it, and each
//! JavaScript worker's folder is the one its build wrote, with a script that is
//! parsed as shipped.

use std::collections::BTreeSet;

use crate::Finding;
use crate::bridge_facts::{Facts, Output};
use crate::bridge_files::{licences_of, shipped_from, shipped_worker};
use crate::bridge_outputs::check_self_contained;
use crate::worker_files::is_js_worker;

fn finding(rule: &'static str, at: &str, message: impl Into<String>) -> Finding {
    Finding::new(rule, at, 0, message)
}

/// What was parsed is what ships: dx copies each bridge output under a hashed
/// name, unchanged, and nothing else ships under a bridge's name. A JavaScript
/// worker's folder ships as [`check_worker_file`] says.
pub(crate) fn check_shipped(facts: &Facts) -> Vec<Finding> {
    let mut findings = Vec::new();
    let mut shipped = BTreeSet::new();
    let mut undeclared = BTreeSet::new();
    for (path, sha256) in &facts.shipped {
        if let Some((worker, file)) = shipped_worker(path).filter(|(name, _)| is_js_worker(name)) {
            // A Rust worker's folder is the byte check's alone.
            let key = format!("worker-{worker}");
            if !facts.manifest.contains_key(&key) {
                if undeclared.insert(key.clone()) {
                    findings.push(finding(
                        "bridge-manifest",
                        path,
                        format!("ships the JavaScript worker `{worker}`, but bridges.json has no `{key}`, so its output was not parsed"),
                    ));
                }
                continue;
            }
            let name = format!("{key}/{file}");
            match facts.outputs.get(&name) {
                Some(output) => {
                    shipped.insert(name);
                    findings.extend(check_worker_file(path, output));
                }
                None => findings.push(finding(
                    "bridge-shipped",
                    path,
                    "is in a worker's folder, but the worker build wrote no such file",
                )),
            }
            continue;
        }
        if !path.starts_with("assets/bridge-") && !path.starts_with("licenses/bridge-") {
            continue;
        }
        let output = output_of(path).and_then(|name| Some((facts.outputs.get(&name)?, name)));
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
                let hash = match licences_of(file) {
                    Some(_) => {
                        ", with `with_hash_suffix(false)`, which build-dioxus.sh moves to licenses/"
                    }
                    None if file.starts_with("worker-") => {
                        " of its folder, `AssetOptions::folder()`"
                    }
                    None => "",
                };
                let message =
                    format!("is not in the Dioxus build: `platform` needs its asset!(){hash}");
                finding("bridge-shipped", file, message)
            }),
    );
    findings
}

/// A file of a JavaScript worker's folder as dx ships it (ADR-0040, amendment of
/// 2026-12-07). dx runs its minifier over each script of a folder asset, with no
/// way to turn it off, so the bytes are not the build's. What ships is in the
/// folder the build wrote, whose name is a hash of the written bytes, so another
/// build's script is not taken for this one's, and it is parsed itself, so it
/// loads nothing either.
fn check_worker_file(path: &str, output: &Output) -> Vec<Finding> {
    let built = output.folder.as_deref().unwrap_or_default();
    if !path.starts_with(&format!("assets/{built}/")) {
        let message = format!("is not in the folder the worker build wrote, `{built}`");
        return vec![finding("bridge-shipped", path, message)];
    }
    let Some(loads) = &output.shipped_loads else {
        let message = "was not parsed as shipped, and dx rewrites a folder's scripts";
        return vec![finding("bridge-shipped", path, message)];
    };
    let mut findings = check_self_contained(path, loads);
    findings.extend(loads.computed_imports.iter().map(|written| {
        let message = format!("has a computed import() ({written}): a worker may have none");
        finding("bridge-output", path, message)
    }));
    findings
}

/// The output a shipped `bridge-*` file is a copy of. dx hashes each file's
/// name but the licences file's, which the module's banner names. That file
/// is at a fixed URL, so `build-dioxus.sh` moves it from `assets/`, which is
/// cached as immutable, to `licenses/`.
fn output_of(path: &str) -> Option<String> {
    path.strip_prefix("licenses/")
        .filter(|file| licences_of(file).is_some())
        .map(str::to_owned)
        .or_else(|| shipped_from(path))
}
