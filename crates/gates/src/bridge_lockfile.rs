//! What a `bridge(<name>)` PR may change in `pnpm-lock.yaml`
//! (`docs/quality/gates.md` → "PR kinds"). The root package shares the file, and
//! no gate judges its tree, so the PR may change only the bridges package's
//! importer and the entries only it reaches. An entry that no importer reaches
//! is held to the same rule: it is unreachable from any build, and still not the
//! bridges' to change.
//!
//! It reads the layout pnpm writes for version 9, by indent: a section, its
//! entries, and an entry's lines. Entries are compared as text. Only the base's
//! dependency lines are followed, to learn what the other importers reach: with
//! their importers and all of those entries unchanged, they resolve as before.
//! A shape it does not know, or an edge it cannot follow, fails.

use std::collections::{BTreeMap, BTreeSet};

use crate::Finding;
use crate::paths::LOCKFILE;
const BRIDGES: &str = "crates/bridges/js";
const VERSION: &str = "lockfileVersion: '9.0'";

/// Entries by key, each with all its lines. A section that holds no entries to
/// follow is one such entry of its own.
type Entries = BTreeMap<String, Vec<String>>;

#[derive(Default)]
struct Lockfile {
    importers: Entries,
    packages: Entries,
    snapshots: Entries,
    /// Every other section, such as `settings` or `overrides`.
    others: Entries,
}

impl Lockfile {
    fn list(&mut self, section: &str) -> Option<&mut Entries> {
        match section {
            "importers" => Some(&mut self.importers),
            "packages" => Some(&mut self.packages),
            "snapshots" => Some(&mut self.snapshots),
            _ => None,
        }
    }
}

/// What a set of importers reach: the keys of two sections.
struct Reached {
    packages: BTreeSet<String>,
    snapshots: BTreeSet<String>,
}

/// Fails each thing `head` changes in `base` beyond what a bridge PR may.
pub fn check_bridge_lockfile(base: &str, head: &str) -> Vec<Finding> {
    let read = |side: &str, text: &str| {
        parse(text).map_err(|error| unreadable(&format!("the {side} lockfile {error}")))
    };
    let (base, head) = match (read("base", base), read("PR's", head)) {
        (Ok(base), Ok(head)) => (base, head),
        (Err(finding), _) | (_, Err(finding)) => return vec![finding],
    };
    let (others, bridges) = match (reached(&base, false), reached(&base, true)) {
        (Ok(others), Ok(bridges)) => (others, bridges),
        (Err(error), _) | (_, Err(error)) => {
            return vec![unreadable(&format!("the base lockfile {error}"))];
        }
    };
    let mut findings = Vec::new();
    for key in differing(&base.others, &head.others) {
        findings.push(changed(key, "changes a section every package shares"));
    }
    for key in differing(&base.importers, &head.importers) {
        if key != BRIDGES {
            findings.push(changed(key, "changes another package's importer"));
        }
    }
    for (before, after, others, bridges) in [
        (
            &base.packages,
            &head.packages,
            &others.packages,
            &bridges.packages,
        ),
        (
            &base.snapshots,
            &head.snapshots,
            &others.snapshots,
            &bridges.snapshots,
        ),
    ] {
        for key in before
            .keys()
            .filter(|key| before.get(*key) != after.get(*key))
        {
            if others.contains(key) {
                findings.push(changed(
                    key,
                    "changes or removes an entry another importer reaches",
                ));
            } else if !bridges.contains(key) {
                findings.push(changed(
                    key,
                    "changes or removes an entry no importer reaches",
                ));
            }
        }
    }
    findings
}

fn changed(at: &str, what: &str) -> Finding {
    let message = format!(
        "{what}: a bridge PR changes only the `{BRIDGES}` importer and what only it reaches"
    );
    Finding::new("bridge-lockfile", at, 0, message)
}

fn unreadable(why: &str) -> Finding {
    let message = format!("{why}, so the change cannot be judged");
    Finding::new("bridge-lockfile", LOCKFILE, 0, message)
}

/// The keys whose entry is added, removed or changed.
fn differing<'a>(base: &'a Entries, head: &'a Entries) -> BTreeSet<&'a String> {
    base.keys()
        .chain(head.keys())
        .filter(|key| base.get(*key) != head.get(*key))
        .collect()
}

fn indent(line: &str) -> usize {
    line.len() - line.trim_start_matches(' ').len()
}

fn unquote(text: &str) -> &str {
    text.strip_prefix('\'')
        .and_then(|text| text.strip_suffix('\''))
        .unwrap_or(text)
}

fn parse(text: &str) -> Result<Lockfile, String> {
    if text.lines().next() != Some(VERSION) {
        return Err(format!("does not start with `{VERSION}`"));
    }
    let mut lockfile = Lockfile::default();
    let mut sections = BTreeSet::new();
    let (mut section, mut entry) = (String::new(), None);
    for line in text.lines().filter(|line| !line.trim().is_empty()) {
        let stray = || format!("holds a line it does not expect: `{line}`");
        if indent(line) == 0 {
            let (name, inline) = line.split_once(':').ok_or_else(stray)?;
            let listed = lockfile.list(name).is_some();
            if !name.chars().all(|c| c.is_ascii_alphanumeric()) || (listed && !inline.is_empty()) {
                return Err(stray());
            }
            if !sections.insert(name) {
                return Err(format!("writes `{name}` twice"));
            }
            if !listed {
                lockfile
                    .others
                    .insert(name.to_owned(), vec![line.to_owned()]);
            }
            (section, entry) = (name.to_owned(), None);
        } else if let Some(entries) = lockfile.list(&section) {
            if indent(line) == 2 {
                let key = entry_key(line).ok_or_else(stray)?;
                if entries.insert(key.clone(), vec![line.to_owned()]).is_some() {
                    return Err(format!("writes `{key}` twice in `{section}`"));
                }
                entry = Some(key);
            } else {
                let lines = entry
                    .as_ref()
                    .filter(|_| indent(line) >= 4)
                    .and_then(|key| entries.get_mut(key));
                lines.ok_or_else(stray)?.push(line.to_owned());
            }
        } else {
            let lines = lockfile.others.get_mut(&section).ok_or_else(stray)?;
            lines.push(line.to_owned());
        }
    }
    Ok(lockfile)
}

/// The key of an entry's first line, which holds nothing else but `{}`.
fn entry_key(line: &str) -> Option<String> {
    let text = line.trim_start();
    let key = text
        .strip_suffix(": {}")
        .or_else(|| text.strip_suffix(':'))?;
    (!key.contains(": ") && !key.contains('{')).then(|| unquote(key).to_owned())
}

/// A dependency line: the name it is installed as, and what it resolved to.
type Edge = (String, String);

/// What the bridges importer reaches (`from_bridges`), or what every other one does.
fn reached(base: &Lockfile, from_bridges: bool) -> Result<Reached, String> {
    let mut queue = Vec::new();
    for (name, lines) in &base.importers {
        if (name == BRIDGES) == from_bridges {
            queue.extend(importer_edges(lines)?);
        }
    }
    let mut reached = Reached {
        packages: BTreeSet::new(),
        snapshots: BTreeSet::new(),
    };
    while let Some((name, version)) = queue.pop() {
        // A link to a workspace directory: its own importer says what it needs.
        if let Some(target) = version.strip_prefix("link:") {
            if target.ends_with("bridges/js") {
                return Err(format!("links `{name}` to the bridges package"));
            }
            continue;
        }
        // An alias's version is the whole key.
        let (key, lines) = [format!("{name}@{version}"), version.clone()]
            .into_iter()
            .find_map(|key| base.snapshots.get_key_value(&key))
            .ok_or_else(|| format!("has no snapshot for `{name}: {version}`"))?;
        if reached.snapshots.insert(key.clone()) {
            // `packages` leaves out the peers a snapshot was resolved with.
            let package = key.split_once('(').map_or(key.as_str(), |(name, _)| name);
            if !base.packages.contains_key(package) {
                return Err(format!("has no package `{package}`"));
            }
            reached.packages.insert(package.to_owned());
            queue.extend(snapshot_edges(lines)?);
        }
    }
    Ok(reached)
}

/// An importer lists, in each of its groups, a name and then its `version`.
fn importer_edges(lines: &[String]) -> Result<Vec<Edge>, String> {
    let mut edges = Vec::new();
    let mut unresolved: Option<&str> = None;
    for line in lines.iter().skip(1) {
        let stray = || format!("holds an importer line it does not expect: `{line}`");
        let text = line.trim_start();
        match indent(line) {
            4 | 6 if unresolved.is_some() => return Err(stray()),
            4 if matches!(
                text,
                "dependencies:" | "devDependencies:" | "optionalDependencies:"
            ) => {}
            6 => unresolved = Some(unquote(text.strip_suffix(':').ok_or_else(stray)?)),
            8 if text.starts_with("specifier: ") => {}
            8 => {
                let version = text.strip_prefix("version: ").ok_or_else(stray)?;
                let name = unresolved.take().ok_or_else(stray)?;
                edges.push((name.to_owned(), unquote(version).to_owned()));
            }
            _ => return Err(stray()),
        }
    }
    match unresolved {
        Some(name) => Err(format!("gives `{name}` no version")),
        None => Ok(edges),
    }
}

fn snapshot_edges(lines: &[String]) -> Result<Vec<Edge>, String> {
    let mut edges = Vec::new();
    let mut listing_edges = false;
    for line in lines.iter().skip(1) {
        let stray = || format!("holds a snapshot line it does not expect: `{line}`");
        let text = line.trim_start();
        match indent(line) {
            4 if matches!(text, "dependencies:" | "optionalDependencies:") => listing_edges = true,
            4 if matches!(
                text,
                "transitivePeerDependencies:" | "optional: true" | "patched: true"
            ) || text.starts_with("id: ") =>
            {
                listing_edges = false;
            }
            6 if listing_edges => {
                let (name, version) = text.split_once(": ").ok_or_else(stray)?;
                edges.push((unquote(name).to_owned(), unquote(version).to_owned()));
            }
            6 if text.starts_with("- ") => {}
            _ => return Err(stray()),
        }
    }
    Ok(edges)
}
