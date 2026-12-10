//! The one edit the `app(home)` PR may make in a default widget's Tool, read
//! from the diff (`entry_edit::is_pub_only`, `pr_source::pub_only_entries`).

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use gates::entry_edit::is_pub_only;
use gates::paths::HOME_WIDGET_TOOLS;
use gates::pr_source::pub_only_entries;

const HEADER: &str = "diff --git a/x b/x\nindex 1..2 100644\n--- a/x\n+++ b/x\n";
const PUB_EDIT: &str = "@@ -9 +9 @@ use x;\n-fn JsonFormatterEntry((): ()) -> Element {\n+pub fn JsonFormatterEntry((): ()) -> Element {\n";

#[test]
fn the_edit_is_the_word_pub_before_an_entry_and_nothing_else() {
    assert!(is_pub_only(&format!("{HEADER}{PUB_EDIT}")));

    // Each case differs from that diff in the one way it names.
    for (why, hunks) in [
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
            "a function that only calls an entry",
            "@@ -9 +9 @@\n-fn helper() -> X { AEntry() }\n+pub fn helper() -> X { AEntry() }\n",
        ),
        (
            "a function named Entry with no key",
            "@@ -9 +9 @@\n-fn Entry() {\n+pub fn Entry() {\n",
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
        (
            "a removed line that begins with dashes",
            "@@ -9 +9 @@\n--- fn AEntry() {\n++++ pub fn AEntry() {\n",
        ),
    ] {
        assert!(!is_pub_only(&format!("{HEADER}{hunks}")), "{why}");
    }
}

#[test]
fn only_the_header_of_a_plain_change_to_a_regular_file_counts() {
    for (why, header) in [
        (
            "a mode change",
            "diff --git a/x b/x\nold mode 100644\nnew mode 100755\nindex 1..2\n--- a/x\n+++ b/x\n",
        ),
        (
            "an executable file",
            "diff --git a/x b/x\nindex 1..2 100755\n--- a/x\n+++ b/x\n",
        ),
        (
            "a symlink",
            "diff --git a/x b/x\nindex 1..2 120000\n--- a/x\n+++ b/x\n",
        ),
        (
            "a new file",
            "diff --git a/x b/x\nnew file mode 100644\nindex 0..2\n--- /dev/null\n+++ b/x\n",
        ),
        (
            "a deleted file",
            "diff --git a/x b/x\ndeleted file mode 100644\nindex 1..0\n--- a/x\n+++ /dev/null\n",
        ),
        ("no header at all", ""),
        (
            "an extra header line",
            "diff --git a/x b/x\nsimilarity index 90%\nindex 1..2 100644\n--- a/x\n+++ b/x\n",
        ),
    ] {
        assert!(!is_pub_only(&format!("{header}{PUB_EDIT}")), "{why}");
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
    let name = key.replace('-', "");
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
    // with no `pub`; one gets it and a mode change; one is left as it was.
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
    // The edit alone, but the file is made executable.
    write(
        &repo,
        "unix-timestamp",
        &format!("pub {}", entry("unix-timestamp")),
    )
    .unwrap();
    git(&repo, &["add", "-A"]).unwrap();
    git(
        &repo,
        &[
            "update-index",
            "--chmod=+x",
            "crates/tools/unix-timestamp/src/lib.rs",
        ],
    )
    .unwrap();
    git(&repo, &["commit", "-q", "-m", "topic"]).unwrap();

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
