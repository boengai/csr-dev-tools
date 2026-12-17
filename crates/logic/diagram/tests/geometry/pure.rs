//! The crate is pure Rust: no browser crate and no timer anywhere in it.

use std::fs;
use std::path::Path;

fn sources(dir: &Path, found: &mut Vec<(String, String)>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            sources(&path, found);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            let text = fs::read_to_string(&path).unwrap_or_default();
            found.push((path.display().to_string(), text));
        }
    }
}

#[test]
fn no_source_of_the_crate_reads_a_clock_or_sets_a_timer_or_reaches_the_browser() {
    let mut found = Vec::new();
    sources(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
        &mut found,
    );
    assert!(found.len() > 30);
    let banned = [
        "std::time",
        "Instant::now",
        "SystemTime",
        "thread::sleep",
        "thread::spawn",
        "web_sys",
        "js_sys",
        "wasm_bindgen",
        "gloo",
        "setTimeout",
        "requestAnimationFrame",
        "dioxus",
    ];
    for (file, text) in &found {
        for word in banned {
            // The doc comments say what the crate does not do: only code counts.
            let code = text
                .lines()
                .filter(|line| !line.trim_start().starts_with("//"));
            assert!(
                !code.clone().any(|line| line.contains(word)),
                "{file} mentions {word}"
            );
        }
    }
}

#[test]
fn the_crate_depends_on_serde_and_serde_json_alone() {
    let manifest = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml"))
        .unwrap_or_default();
    let dependencies = manifest.split("[dependencies]").nth(1).unwrap_or_default();
    let section = dependencies.split("\n[").next().unwrap_or_default();
    let names: Vec<&str> = section
        .lines()
        .filter_map(|line| line.split('=').next())
        .map(str::trim)
        .filter(|name| !name.is_empty() && !name.starts_with('#'))
        .collect();
    assert_eq!(names, ["serde", "serde_json"]);
}
