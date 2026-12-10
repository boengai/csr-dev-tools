//! The one edit the `app(home)` PR may make in a default widget's Tool, read
//! from the diff (`entry_edit::is_pub_only`, `pr_source::pub_only_entries`).

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use gates::entry_edit::is_pub_only;
use gates::paths::HOME_WIDGET_TOOLS;
use gates::pr_source::pub_only_entries;

#[test]
fn the_edit_is_the_word_pub_before_an_entry_and_nothing_else() {
    let pub_edit = "diff --git a/x b/x\nindex 1..2 100644\n--- a/x\n+++ b/x\n@@ -9 +9 @@ use x;\n-fn JsonFormatterEntry((): ()) -> Element {\n+pub fn JsonFormatterEntry((): ()) -> Element {\n";
    assert!(is_pub_only(pub_edit));

    for (why, diff) in [
        ("nothing", ""),
        (
            "another line besides",
            "@@ -1 +1 @@\n-fn AEntry() {\n+pub fn AEntry() {\n@@ -9,0 +10 @@\n+// hi\n",
        ),
        (
            "an added line only",
            "@@ -9,0 +10 @@\n+pub fn AEntry() {}\n",
        ),
        ("a removed line only", "@@ -9 +8,0 @@\n-fn AEntry() {}\n"),
        (
            "a changed signature",
            "@@ -9 +9 @@\n-fn AEntry() {\n+pub fn AEntry(x: u8) {\n",
        ),
        (
            "pub(crate)",
            "@@ -9 +9 @@\n-fn AEntry() {\n+pub(crate) fn AEntry() {\n",
        ),
        (
            "a function that is no entry",
            "@@ -9 +9 @@\n-fn helper() {\n+pub fn helper() {\n",
        ),
        (
            "a rename",
            "@@ -9 +9 @@\n-fn AEntry() {\n+pub fn BEntry() {\n",
        ),
        (
            "two entries",
            "@@ -9 +9 @@\n-fn AEntry() {\n+pub fn AEntry() {\n@@ -20 +20 @@\n-fn BEntry() {\n+pub fn BEntry() {\n",
        ),
        (
            "already pub, made pub again",
            "@@ -9 +9 @@\n-pub fn AEntry() {\n+pub pub fn AEntry() {\n",
        ),
        (
            "an indented fn, as in an impl",
            "@@ -9 +9 @@\n-    fn AEntry() {\n+    pub fn AEntry() {\n",
        ),
    ] {
        assert!(!is_pub_only(diff), "{why}");
    }
}

fn git(repo: &Path, args: &[&str]) -> Result<String, String> {
    let output = Command::new("git")
        .args([
            "-c",
            "user.name=gates",
            "-c",
            "user.email=gates@example.invalid",
            "-c",
            "commit.gpgsign=false",
        ])
        .args(args)
        .current_dir(repo)
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_INDEX_FILE")
        .output()
        .map_err(|error| error.to_string())?;
    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
    } else {
        Err(String::from_utf8_lossy(&output.stderr).into_owned())
    }
}

fn write(repo: &Path, key: &str, text: &str) -> Result<(), String> {
    let path = repo.join(format!("crates/tools/{key}/src/lib.rs"));
    let dir = path.parent().ok_or("no parent")?;
    fs::create_dir_all(dir).map_err(|error| error.to_string())?;
    fs::write(path, text).map_err(|error| error.to_string())
}

fn entry(key: &str) -> String {
    let name = key.replace('-', "_");
    format!("fn {name}Entry((): ()) -> Element {{\n    rsx! {{}}\n}}\n")
}

fn repo(name: &str) -> Result<PathBuf, String> {
    let repo = std::env::temp_dir().join(format!("gates-{name}-{}", std::process::id()));
    if repo.exists() {
        fs::remove_dir_all(&repo).map_err(|error| error.to_string())?;
    }
    fs::create_dir_all(&repo).map_err(|error| error.to_string())?;
    git(&repo, &["init", "-q", "-b", "develop"])?;
    for key in HOME_WIDGET_TOOLS {
        write(&repo, key, &entry(key))?;
    }
    git(&repo, &["add", "-A"])?;
    git(&repo, &["commit", "-q", "-m", "base"])?;
    git(&repo, &["switch", "-q", "-c", "topic"])?;
    Ok(repo)
}

#[test]
fn the_diff_decides_which_tool_files_hold_only_the_pub_edit() {
    let repo = repo("home-pub").unwrap();
    // Three get the edit alone; one gets it with another line; one is changed
    // with no `pub`; two are left as they were.
    for key in ["json-formatter", "uuid-generator", "base64-codec"] {
        write(&repo, key, &format!("pub {}", entry(key))).unwrap();
    }
    write(
        &repo,
        "jwt-decoder",
        &format!("pub {}// more\n", entry("jwt-decoder")),
    )
    .unwrap();
    write(
        &repo,
        "regex-tester",
        &entry("regex-tester").replace("rsx! {}", "rsx! { p {} }"),
    )
    .unwrap();
    git(&repo, &["commit", "-q", "-a", "-m", "topic"]).unwrap();

    let found = pub_only_entries(&repo, "develop", "topic").unwrap();
    let expect: BTreeSet<String> = ["json-formatter", "uuid-generator", "base64-codec"]
        .iter()
        .map(|key| format!("crates/tools/{key}/src/lib.rs"))
        .collect();
    fs::remove_dir_all(&repo)
        .map_err(|error| error.to_string())
        .unwrap();
    assert_eq!(found, expect);
}

#[test]
fn a_ref_git_cannot_resolve_is_an_error_and_no_empty_pass() {
    let repo = repo("home-pub-bad").unwrap();
    let result = pub_only_entries(&repo, "develop", "no-such-ref");
    fs::remove_dir_all(&repo)
        .map_err(|error| error.to_string())
        .unwrap();
    assert!(result.is_err());
}
