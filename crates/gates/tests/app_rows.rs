//! The rows of the app's late-loaded modules (`docs/quality/gates.md` →
//! "Byte ceilings"): an `app(…)` PR adds them, in the ceiling file it may then
//! touch, and nothing else there.

use std::path::Path;

use gates::bytes::Rows;
use gates::ceiling_rows::check_ceiling_rows;
use gates::paths::CEILING_FILE;
use gates::pr_kind::{ChangedFile, Kind, PathContext, check_paths};

const NONE: [&str; 0] = [];

fn row_set(pairs: &[(&str, u64)]) -> Rows {
    pairs
        .iter()
        .map(|(key, bytes)| ((*key).to_owned(), *bytes))
        .collect()
}

fn ats(findings: &[gates::Finding]) -> Vec<String> {
    findings.iter().map(|finding| finding.at.clone()).collect()
}

fn foundation(layer: &str) -> Kind {
    Kind::Foundation {
        layer: layer.to_owned(),
        part: "home".to_owned(),
    }
}

#[test]
fn an_app_pr_adds_the_rows_of_the_apps_own_modules_and_no_other() {
    let app = foundation("app");
    let base = row_set(&[("wasm:main", 100)]);
    let own = row_set(&[
        ("wasm:main", 100),
        ("wasm:DashboardEntry", 1),
        ("wasm:HomeWidgetsEntry", 1),
        ("wasm:PaletteEntry", 1),
        ("wasm:SettingsEntry", 1),
        ("wasm:SidebarEntry", 1),
    ]);
    assert_eq!(ats(&check_ceiling_rows(&app, &[], &base, &own)), NONE);

    // A Tool's row and a raise stay out of its reach.
    let other = row_set(&[("wasm:main", 101), ("wasm:UuidGeneratorEntry", 1)]);
    assert_eq!(
        ats(&check_ceiling_rows(&app, &[], &base, &other)),
        vec!["wasm:main", "wasm:UuidGeneratorEntry"]
    );
}

#[test]
fn no_other_layer_adds_the_apps_rows() {
    let base = row_set(&[("wasm:main", 100)]);
    let head = row_set(&[("wasm:main", 100), ("wasm:DashboardEntry", 1)]);
    assert_eq!(
        ats(&check_ceiling_rows(&foundation("ui"), &[], &base, &head)),
        vec!["wasm:DashboardEntry"]
    );
}

#[test]
fn an_app_pr_may_touch_the_ceiling_file_and_a_ui_pr_may_not() {
    let files = [ChangedFile::new("docs/perf/byte-ceilings.json", 1, 0)];
    let rules = |kind| -> Vec<&'static str> {
        check_paths(&kind, &files, &PathContext::default())
            .into_iter()
            .map(|finding| finding.rule)
            .collect()
    };
    assert_eq!(rules(foundation("app")), NONE);
    assert_eq!(rules(foundation("ui")), vec!["gate-file-mixing"]);
}

/// The row check sees a change to the ceiling file's own path. Behind a
/// symlink, there or on a folder above, a later PR would change the rows by
/// editing what it leads to.
#[test]
fn the_ceiling_file_is_reached_through_no_symlink() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap();
    let file = root.join(CEILING_FILE);
    assert_eq!(file.canonicalize().unwrap(), file);
}
