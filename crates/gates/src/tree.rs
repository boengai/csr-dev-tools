//! Runs every manifest, registry and source check over a real tree: the
//! wiring behind `tests/real_tree.rs` and the PR checks.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use crate::paths::{PORTED_LIST, TOOL_ROUTES};
use crate::pr_kind::PathContext;
use crate::registry::{
    Route, ToolSets, check_every_tool_ported, check_opt_out_adrs, check_routes_read,
    check_tool_sets, parse_ported_list, parse_tool_routes, registry_tools,
};
use crate::sources::{FileContext, SourceFile, check_file, check_tool_entries};
use crate::workspace::{Layer, Member, Workspace};
use crate::{Finding, layers, manifests};

pub fn check_tree(root: &Path) -> Result<Vec<Finding>, String> {
    let workspace =
        Workspace::load(root).map_err(|error| format!("cannot read the workspace: {error}"))?;
    let routes = read_routes(root)?;
    let mut findings = layers::check(&workspace);
    findings.extend(manifests::check_inheritance(&workspace));
    findings.extend(check_routes_read(&routes));
    findings.extend(check_opt_out_adrs(&routes, &adr_files(root)?));
    let sets = tool_sets(root, &workspace, &routes, &mut findings);
    findings.extend(check_tool_sets(&sets));
    findings.extend(check_every_tool_ported(
        &registry_tools(),
        &sets.ported_list,
    ));
    for member in workspace.gated() {
        let files = read_sources(root, member)?;
        let custom_tool = match &member.layer {
            Layer::Tool { key } => routes
                .iter()
                .any(|route| route.key == *key && route.layout == "custom"),
            _ => false,
        };
        for (file, crate_root) in &files {
            let context = FileContext {
                layer: member.layer.clone(),
                crate_root: *crate_root,
                custom_tool,
            };
            findings.extend(check_file(&context, file));
        }
        if matches!(member.layer, Layer::Tool { .. }) {
            let sources: Vec<SourceFile> = files.into_iter().map(|(file, _)| file).collect();
            findings.extend(check_tool_entries(member.name(), &sources));
        }
    }
    Ok(findings)
}

/// For the path check: each logic crate's users among the Tool crates.
pub fn path_context(root: &Path) -> Result<PathContext, String> {
    let workspace =
        Workspace::load(root).map_err(|error| format!("cannot read the workspace: {error}"))?;
    Ok(PathContext {
        logic_users: logic_users(&workspace),
        worker_logic: worker_logic(&workspace),
        ..PathContext::default()
    })
}

/// Each logic crate (by `<name>`) and the Tools that use it, directly or
/// through other logic crates.
pub fn logic_users(workspace: &Workspace) -> BTreeMap<String, BTreeSet<String>> {
    let mut users: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for member in &workspace.members {
        if let Layer::Tool { key } = &member.layer {
            for name in logic_reach(workspace, member) {
                users.entry(name).or_default().insert(key.clone());
            }
        }
    }
    users
}

/// The logic crates (by `<name>`) that some worker uses, directly or through
/// other logic crates.
pub fn worker_logic(workspace: &Workspace) -> BTreeSet<String> {
    workspace
        .members
        .iter()
        .filter(|member| matches!(member.layer, Layer::Worker { .. }))
        .flat_map(|member| logic_reach(workspace, member))
        .collect()
}

/// The logic crates a member depends on, directly or through other logic
/// crates.
fn logic_reach(workspace: &Workspace, member: &Member) -> BTreeSet<String> {
    let logic_deps = |member: &Member| -> Vec<String> {
        member
            .package
            .dependencies
            .iter()
            .filter_map(|dep| dep.name.strip_prefix("logic-"))
            .map(str::to_owned)
            .collect()
    };
    let mut reached = BTreeSet::new();
    let mut pending = logic_deps(member);
    while let Some(name) = pending.pop() {
        if reached.insert(name.clone())
            && let Some(logic) = workspace.member(&format!("logic-{name}"))
        {
            pending.extend(logic_deps(logic));
        }
    }
    reached
}

fn read_routes(root: &Path) -> Result<Vec<Route>, String> {
    let text = fs::read_to_string(root.join(TOOL_ROUTES))
        .map_err(|error| format!("cannot read {TOOL_ROUTES}: {error}"))?;
    let routes = parse_tool_routes(&text);
    if routes.is_empty() {
        return Err(format!(
            "read no Tool from {TOOL_ROUTES}: has its layout changed?"
        ));
    }
    Ok(routes)
}

fn adr_files(root: &Path) -> Result<Vec<String>, String> {
    let entries = fs::read_dir(root.join("docs/adr"))
        .map_err(|error| format!("cannot list docs/adr: {error}"))?;
    Ok(entries
        .filter_map(Result::ok)
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect())
}

fn tool_sets(
    root: &Path,
    workspace: &Workspace,
    routes: &[Route],
    findings: &mut Vec<Finding>,
) -> ToolSets {
    let directories: BTreeSet<String> = workspace
        .members
        .iter()
        .filter_map(|member| match &member.layer {
            Layer::Tool { key } => Some(key.clone()),
            _ => None,
        })
        .collect();
    let registry_keys = routes.iter().map(|route| route.key.clone()).collect();
    let Some(app) = workspace
        .members
        .iter()
        .find(|member| member.layer == Layer::App)
    else {
        // No app yet: the other two sets are empty, so every Tool crate is reported.
        return ToolSets {
            directories,
            registry_keys,
            ..ToolSets::default()
        };
    };
    let app_dependencies = app
        .package
        .dependencies
        .iter()
        .filter_map(|dep| dep.name.strip_prefix("tool-"))
        .map(str::to_owned)
        .collect();
    let ported_list = ported_list(root).unwrap_or_else(|error| {
        findings.push(Finding::new("tool-sets", PORTED_LIST, 0, error));
        BTreeSet::new()
    });
    ToolSets {
        directories,
        app_dependencies,
        ported_list,
        registry_keys,
    }
}

/// `app`'s ported-Tool list, read from the tree.
pub fn ported_list(root: &Path) -> Result<BTreeSet<String>, String> {
    let text = fs::read_to_string(root.join(PORTED_LIST))
        .map_err(|error| format!("cannot read the ported-Tool list: {error}"))?;
    parse_ported_list(&text)
}

/// The spec files the Dioxus run can take journeys from, each as its path from
/// `e2e/`. It leaves out what `journeys` never runs (`testIgnore` in
/// `e2e/parity/config.ts`).
pub fn journey_files(root: &Path) -> Result<BTreeSet<String>, String> {
    let e2e = root.join("e2e");
    let mut pending = vec![e2e.clone()];
    let mut files = BTreeSet::new();
    while let Some(dir) = pending.pop() {
        let entries = fs::read_dir(&dir)
            .map_err(|error| format!("cannot list {}: {error}", dir.display()))?;
        for path in entries.filter_map(Result::ok).map(|entry| entry.path()) {
            if path.is_dir() {
                pending.push(path);
                continue;
            }
            let name = path.strip_prefix(&e2e).unwrap_or(&path).to_string_lossy();
            let name = name.replace('\\', "/");
            let ignored = name.starts_with("parity/")
                || name.starts_with("perf/")
                || name == "persistence.spec.ts";
            if name.ends_with(".spec.ts") && !ignored {
                files.insert(name);
            }
        }
    }
    Ok(files)
}

/// Every `.rs` file under the member, with whether it is the crate root.
fn read_sources(root: &Path, member: &Member) -> Result<Vec<(SourceFile, bool)>, String> {
    let dir = root.join(&member.dir);
    let mut paths = Vec::new();
    collect_rust_files(&dir, &root.join("crates/gates/fixtures"), &mut paths)
        .map_err(|error| format!("cannot walk {}: {error}", member.dir))?;
    paths.sort();
    paths
        .into_iter()
        .map(|path| {
            let text = fs::read_to_string(&path)
                .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
            let relative = path
                .strip_prefix(root)
                .unwrap_or(&path)
                .to_string_lossy()
                .replace('\\', "/");
            let crate_root =
                relative.ends_with("/src/lib.rs") || relative.ends_with("/src/main.rs");
            Ok((
                SourceFile {
                    path: relative,
                    text,
                },
                crate_root,
            ))
        })
        .collect()
}

fn collect_rust_files(
    dir: &Path,
    fixtures: &Path,
    paths: &mut Vec<std::path::PathBuf>,
) -> std::io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        let is_target = path.file_name().is_some_and(|name| name == "target");
        if path.is_dir() {
            // The gates crate's must-fail fixtures and build output are not source.
            if path != fixtures && !is_target {
                collect_rust_files(&path, fixtures, paths)?;
            }
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            paths.push(path);
        }
    }
    Ok(())
}
