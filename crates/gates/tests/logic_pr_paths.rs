//! What a `logic(<name>)` PR may change beside its crate: the worker folder
//! names, when a worker is built from that crate, and the differential golden
//! of a Tool that uses it (docs/quality/gates.md → "PR kinds").

use std::path::Path;

use gates::pr_kind::{ChangedFile, PathContext, check_paths, parse_title};
use gates::workspace::Workspace;

const FOLDERS: &str = "crates/platform/src/workers/folders.rs";

const GOLDEN_T: &str = "crates/tools/t/tests/javascript/corpus.json";
const DIFFERENCES_T: &str = "crates/tools/t/tests/javascript/differences.json";
const GOLDEN_OTHER: &str = "crates/tools/other/tests/javascript/corpus.json";

/// The context of `fixtures/workspaces/logic-pr-files`: `worker-w` and
/// `tool-t` are built from `logic-direct`, which is built from
/// `logic-indirect`; `logic-unused` goes into no worker, and only `tool-other`
/// uses it.
fn context() -> Result<PathContext, String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/workspaces/logic-pr-files");
    let workspace = Workspace::load(&root).map_err(|error| format!("{error:?}"))?;
    Ok(PathContext {
        logic_users: gates::tree::logic_users(&workspace),
        worker_logic: gates::tree::worker_logic(&workspace),
        ..PathContext::default()
    })
}

fn try_rules(title: &str, paths: &[&str]) -> Result<Vec<&'static str>, String> {
    let files: Vec<ChangedFile> = paths
        .iter()
        .map(|path| ChangedFile::new(*path, 1, 0))
        .collect();
    let kind = parse_title(title).map_err(|finding| format!("{finding:?}"))?;
    Ok(check_paths(&kind, &files, &context()?)
        .into_iter()
        .map(|finding| finding.rule)
        .collect())
}

/// The rules the path check fails the files of a PR by, in a test.
macro_rules! rules {
    ($title:expr, $paths:expr $(,)?) => {
        try_rules($title, $paths).unwrap()
    };
}

#[test]
fn a_worker_reaches_the_logic_it_uses_directly_and_through_other_logic() {
    let reached: Vec<String> = context().unwrap().worker_logic.into_iter().collect();
    assert_eq!(reached, ["direct", "indirect"]);
}

#[test]
fn a_logic_crate_a_worker_uses_may_change_the_folder_names_with_its_own_files() {
    for name in ["direct", "indirect"] {
        let own = format!("crates/logic/{name}/src/lib.rs");
        assert_eq!(
            rules!(&format!("logic({name}): x"), &[&own, FOLDERS]),
            Vec::<&str>::new(),
            "{name}"
        );
    }
}

#[test]
fn a_logic_crate_no_worker_uses_may_not() {
    assert_eq!(
        rules!(
            "logic(unused): x",
            &["crates/logic/unused/src/lib.rs", FOLDERS]
        ),
        ["pr-paths"]
    );
}

#[test]
fn no_other_kind_may() {
    for title in [
        "port(hash-generator): x",
        "split(direct): x",
        "ui(button): x",
        "app(home): x",
        "gates: x",
        "docs: x",
    ] {
        assert_eq!(rules!(title, &[FOLDERS]), ["pr-paths"], "{title}");
    }
    // A worker PR changes it, as before.
    assert_eq!(rules!("worker(w): x", &[FOLDERS]), Vec::<&str>::new());
}

#[test]
fn nothing_else_opens_up_for_the_logic_pr_of_a_worker() {
    // The worker's crate, its variant, its row and the build stay `worker(…)`'s.
    let found = rules!(
        "logic(direct): x",
        &[
            "crates/logic/direct/src/lib.rs",
            "crates/platform/src/workers.rs",
            "crates/workers/w/src/lib.rs",
            "docs/perf/byte-ceilings.json",
            "package.json",
        ],
    );
    assert_eq!(
        found,
        ["pr-paths", "pr-paths", "gate-file-mixing", "pr-paths"]
    );
}

#[test]
fn the_real_workspace_has_workers_with_logic() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let context = gates::tree::path_context(&root).unwrap();
    assert!(!context.worker_logic.is_empty());
}

#[test]
fn a_logic_crate_may_change_the_golden_of_a_tool_that_uses_it() {
    for name in ["direct", "indirect"] {
        let own = format!("crates/logic/{name}/src/lib.rs");
        assert_eq!(
            rules!(&format!("logic({name}): x"), &[&own, GOLDEN_T]),
            Vec::<&str>::new(),
            "{name}"
        );
    }
    assert_eq!(
        rules!("logic(unused): x", &[GOLDEN_OTHER]),
        Vec::<&str>::new()
    );
}

#[test]
fn nor_the_differences_file_of_a_tool_that_uses_it() {
    assert_eq!(
        rules!("logic(direct): x", &[DIFFERENCES_T, GOLDEN_T]),
        Vec::<&str>::new()
    );
    assert_eq!(rules!("logic(unused): x", &[DIFFERENCES_T]), ["pr-paths"]);
    assert_eq!(rules!("split(direct): x", &[DIFFERENCES_T]), ["pr-paths"]);
}

#[test]
fn not_the_golden_of_a_tool_that_does_not() {
    assert_eq!(rules!("logic(direct): x", &[GOLDEN_OTHER]), ["pr-paths"]);
    assert_eq!(rules!("logic(unused): x", &[GOLDEN_T]), ["pr-paths"]);
}

#[test]
fn nothing_else_of_the_tool_opens_up() {
    assert_eq!(
        rules!(
            "logic(direct): x",
            &[
                "crates/tools/t/tests/javascript/corpus.mjs",
                "crates/tools/t/tests/javascript/other.json",
                "crates/tools/t/tests/javascript/differences.json.bak",
                "crates/tools/t/tests/javascript/sub/differences.json",
                "crates/tools/t/tests/javascript/sub/corpus.json",
                "crates/tools/t/tests/corpus.json",
                "crates/tools/t/src/lib.rs",
                "crates/tools/t/src/tests.rs",
            ]
        ),
        ["pr-paths"; 8]
    );
}

#[test]
fn no_other_kind_may_change_a_golden_but_its_own_tools_port() {
    for title in [
        "split(direct): x",
        "ui(button): x",
        "app(home): x",
        "worker(w): x",
        "gates: x",
        "docs: x",
        "port(other): x",
    ] {
        assert_eq!(rules!(title, &[GOLDEN_T]), ["pr-paths"], "{title}");
    }
    assert_eq!(rules!("port(t): x", &[GOLDEN_T]), Vec::<&str>::new());
}
