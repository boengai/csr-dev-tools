//! ADR-0035's layer allowlist and ADR-0034's crate ban, proven on a must-fail
//! fixture workspace whose members each break one rule.

use std::path::Path;

use gates::layers;
use gates::workspace::Workspace;

fn fixture() -> Result<Vec<String>, cargo_metadata::Error> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/workspaces/layers");
    let workspace = Workspace::load(&root)?;
    let mut found: Vec<String> = layers::check(&workspace)
        .iter()
        .map(|f| format!("{} {} {}", f.rule, f.at, f.message))
        .collect();
    found.sort();
    Ok(found)
}

#[test]
fn the_layers_fixture_fails_on_every_planted_edge() {
    let found = fixture().unwrap();
    let expect = [
        ("layers", "app", "worker-pdf"),
        ("layers", "app", "logic-pdf"),
        ("layers", "app", "logic-bg-removal"),
        ("layers", "worker-bg-removal", "serde"),
        ("layers", "worker-bg-removal", "dioxus"),
        ("layers", "worker-bg-removal", "wasm-bindgen-test"),
        ("layers", "ui", "dioxus/web"),
        ("banned-crate", "ui", "dioxus-primitives"),
        ("layers", "ui", "wasm-bindgen-test"),
        ("layers", "persist", "dioxus"),
        ("layers", "registry", "serde"),
        ("layers", "logic-pdf", "wasm-bindgen"),
        ("layers", "tool-alpha", "tool-gamma"),
        ("layers", "tool-alpha", "web-sys"),
        ("banned-crate", "tool-alpha", "dioxus-motion"),
        ("layers", "tool-gamma", "tool-beta"),
        ("layers", "tool-gamma", "[features]"),
        ("layers", "tool-gamma", "bundle-lean"),
        ("layers", "ui", "bundle-lean"),
        ("layers", "bundle-home", "platform"),
        ("layers", "bundle-home", "bundle-lean"),
        ("layers", "bundle-home", "web-sys"),
        ("banned-crate", "wrapped", "dioxus-motion"),
        ("layers", "stray", "not in any layer"),
    ];
    for (rule, at, needle) in expect {
        assert!(
            found
                .iter()
                .any(|line| line.starts_with(&format!("{rule} {at} ")) && line.contains(needle)),
            "missing {rule} {at} {needle} in {found:#?}"
        );
    }
    assert_eq!(found.len(), expect.len(), "unexpected findings: {found:#?}");
}

#[test]
fn clean_members_raise_nothing() {
    let found = fixture().unwrap();
    assert!(
        !found.iter().any(
            |line| line.split(' ').nth(1).is_some_and(|at| at == "platform"
                || at == "worker-pdf"
                || at == "logic-table"
                || at == "logic-bg-removal"
                || at == "bundle-lean")
        ),
        "{found:#?}"
    );
}

/// A bundle is the one layer between `app` and the Tools it holds a split point
/// over (ADR-0035, "Amendment, 2026-12-10: a bundle"): `app` takes it, it takes
/// Tools, `ui` and `registry`, and nothing else takes it.
#[test]
fn a_bundle_is_taken_by_app_alone_and_takes_tools_ui_and_registry_only() {
    let found = fixture().unwrap();
    let at = |name: &str| -> Vec<&String> {
        found
            .iter()
            .filter(|line| line.starts_with(&format!("layers {name} ")))
            .collect()
    };
    // app → bundle-home, bundle-home → tool-gamma, ui, registry: no finding.
    assert!(!at("app").iter().any(|line| line.contains("bundle-home")));
    assert!(!at("bundle-home").iter().any(|line| {
        line.contains("tool-gamma") || line.contains(" ui ") || line.contains("registry")
    }));
    // A Tool, `ui` and another bundle may not take one.
    assert_eq!(
        at("tool-gamma")
            .iter()
            .filter(|l| l.contains("bundle-lean"))
            .count(),
        1
    );
    assert_eq!(
        at("ui")
            .iter()
            .filter(|l| l.contains("bundle-lean"))
            .count(),
        1
    );
    assert_eq!(
        at("bundle-home")
            .iter()
            .filter(|l| l.contains("bundle-lean"))
            .count(),
        1
    );
}

#[test]
fn a_tool_uses_the_logic_its_logic_uses() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/workspaces/logic-users");
    let users = gates::tree::logic_users(&Workspace::load(&root).unwrap());
    let shared: Vec<&String> = users["shared"].iter().collect();
    assert_eq!(shared, vec!["alpha"]);
}

#[test]
fn platform_takes_the_browser_test_harness_as_a_dev_dependency_only() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/workspaces/layers-platform");
    let workspace = Workspace::load(&root).unwrap();
    let found: Vec<String> = layers::check(&workspace)
        .iter()
        .map(|f| format!("{} {} {}", f.rule, f.at, f.message))
        .collect();
    // The dev-dependency passes; the normal one, declared as well, is the one finding.
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(
        found[0].starts_with("layers platform ") && found[0].contains("wasm-bindgen-test"),
        "{found:#?}"
    );
}
