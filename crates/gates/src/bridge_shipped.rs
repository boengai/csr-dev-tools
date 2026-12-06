//! What the Dioxus build ships, part of the bridge output check
//! (`docs/quality/gates.md` → "Engine bridges"): each output is in the build
//! with the bytes that were parsed, under the name `dx` gives it.

use std::collections::BTreeSet;

use crate::Finding;
use crate::bridge_facts::Facts;
use crate::bridge_files::{licences_of, shipped_from, shipped_worker};
use crate::worker_files::is_js_worker;

fn finding(rule: &'static str, at: &str, message: impl Into<String>) -> Finding {
    Finding::new(rule, at, 0, message)
}

/// What was parsed is what ships: dx copies each output under a hashed name,
/// unchanged, and nothing else ships under a bridge's name. A JavaScript worker's
/// folder ships under `worker-<name>-dxh<hex>`, its files unchanged inside.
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
            let message = match facts.outputs.get(&name) {
                Some(output) => {
                    shipped.insert(name);
                    (output.sha256 != *sha256)
                        .then_some("does not hold the bytes the worker build wrote")
                }
                None => Some("is in a worker's folder, but the worker build wrote no such file"),
            };
            findings.extend(message.map(|message| finding("bridge-shipped", path, message)));
            continue;
        }
        if !path.starts_with("assets/bridge-") {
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
                    Some(_) => ", with `with_hash_suffix(false)`",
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

/// The output a shipped `bridge-*` file is a copy of. dx hashes each file's
/// name but the licences file's, which the module's banner names.
fn output_of(path: &str) -> Option<String> {
    path.strip_prefix("assets/")
        .filter(|file| licences_of(file).is_some())
        .map(str::to_owned)
        .or_else(|| shipped_from(path))
}
