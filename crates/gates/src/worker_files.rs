//! How a worker package's files are named, which is all that ties a file in a
//! build to its worker: the byte check reads it here (ADR-0040 §2 and §6).
//!
//! `dx` ships each worker as a folder asset, `assets/worker-<name>-dxh<hex>/`,
//! and the files inside keep their names. The row `worker:<name>` is the sum
//! of every file under such a folder: there is no list to keep in step. The
//! folder holds exactly its worker's files, so a smaller total from a dropped
//! wasm cannot pass under its ceiling.

use std::collections::{BTreeMap, BTreeSet};

use crate::Finding;
use crate::bridge_files::is_bridge_name;
use crate::bytes::Rows;

/// Workers written in JavaScript: a folder with an `entry.js` and nothing else.
/// Every other worker is a Rust package built by `wasm-bindgen --target web`.
const JS_WORKERS: [&str; 1] = ["regex"];

/// Whether the worker is written in JavaScript, not Rust.
pub fn is_js_worker(name: &str) -> bool {
    JS_WORKERS.contains(&name)
}

/// A worker's row in the ceiling file: the sum of the files of its folder.
pub fn row_key(name: &str) -> String {
    format!("worker:{name}")
}

/// The files a worker's folder holds: `entry.js` for every worker, and for a
/// Rust worker the glue and wasm that `wasm-bindgen` writes under its name.
pub fn expected_files(name: &str) -> Vec<String> {
    let mut files = vec!["entry.js".to_owned()];
    if !is_js_worker(name) {
        files.push(format!("{name}.js"));
        files.push(format!("{name}_bg.wasm"));
    }
    files
}

/// The folder, worker and file of a path in the build, if it is a file under
/// a worker's folder: `assets/worker-<name>-dxh<hex>/<file>`.
fn worker_of(path: &str) -> Option<(&str, &str, &str)> {
    let (folder, file) = path.strip_prefix("assets/")?.split_once('/')?;
    let (name, hash) = folder.strip_prefix("worker-")?.rsplit_once("-dxh")?;
    let hashed = !hash.is_empty() && hash.bytes().all(|b| b.is_ascii_hexdigit());
    (hashed && is_bridge_name(name) && !file.is_empty()).then_some((folder, name, file))
}

/// The worker folders of a build, by folder, each with its files' sizes.
#[derive(Default)]
pub struct Workers<'a> {
    folders: BTreeMap<&'a str, (&'a str, BTreeMap<&'a str, u64>)>,
}

impl<'a> Workers<'a> {
    /// Takes a build file in if it is under a worker's folder.
    pub fn add(&mut self, path: &'a str, bytes: u64) -> bool {
        let Some((folder, name, file)) = worker_of(path) else {
            return false;
        };
        self.folders
            .entry(folder)
            .or_insert_with(|| (name, BTreeMap::new()))
            .1
            .insert(file, bytes);
        true
    }

    /// Adds each worker's row, and returns what is wrong with its folders: a
    /// second build of one worker, a file the worker does not have and a file
    /// it lacks.
    pub fn into_rows(self, rows: &mut Rows) -> Vec<Finding> {
        let mut findings = Vec::new();
        let mut seen = BTreeSet::new();
        for (folder, (name, files)) in &self.folders {
            let key = row_key(name);
            *rows.entry(key.clone()).or_default() += files.values().sum::<u64>();
            if !seen.insert(*name) {
                findings.push(Finding::new(
                    "bytes",
                    &key,
                    0,
                    "a second build of one worker folder: two folders claim its bytes",
                ));
            }
            let expected = expected_files(name);
            for file in expected
                .iter()
                .filter(|file| !files.contains_key(file.as_str()))
            {
                findings.push(Finding::new(
                    "bytes",
                    &key,
                    0,
                    format!("{folder} holds no {file}"),
                ));
            }
            for file in files
                .keys()
                .filter(|file| !expected.iter().any(|e| e == **file))
            {
                findings.push(Finding::new(
                    "bytes",
                    format!("assets/{folder}/{file}"),
                    0,
                    format!(
                        "is not one of the files of worker {name}: {}",
                        expected.join(", ")
                    ),
                ));
            }
        }
        findings
    }
}
