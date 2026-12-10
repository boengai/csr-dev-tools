//! The one edit the `app(home)` PR may make in a default widget's Tool: its
//! entry function becomes `pub` (`docs/quality/gates.md` → "PR kinds"). The path
//! check sees file names, so this reads the diff itself.

/// Whether `diff` (`git diff -U0 --no-renames` of one file) is exactly the edit
/// that makes an entry function `pub`: the header of a change to a regular
/// file whose mode stays `100644`, and one hunk that removes one line, `fn
/// <Name>Entry(…`, and adds that very line with `pub ` in front. A mode change,
/// a symlink, a new, deleted or binary file, a second hunk, another line, a
/// different function or a changed signature is not that edit.
pub fn is_pub_only(diff: &str) -> bool {
    let mut header = Vec::new();
    let mut removed = Vec::new();
    let mut added = Vec::new();
    let mut hunks = 0;
    for line in diff.lines() {
        if line.starts_with("@@") {
            hunks += 1;
        } else if hunks == 0 {
            header.push(line);
        } else if let Some(text) = line.strip_prefix('-') {
            removed.push(text);
        } else if let Some(text) = line.strip_prefix('+') {
            added.push(text);
        }
    }
    let (&[old], &[new]) = (removed.as_slice(), added.as_slice()) else {
        return false;
    };
    hunks == 1
        && plain_header(&header)
        && is_entry_line(old)
        && new.strip_prefix("pub ") == Some(old)
}

/// `diff --git`, `index <a>..<b> 100644`, `---` and `+++`, and nothing else: the
/// header of a change that leaves a regular file's mode as it was. A mode
/// change adds `old mode` and `new mode`, a new or deleted file `new file mode`
/// or `deleted file mode`, and a symlink says `120000`.
fn plain_header(header: &[&str]) -> bool {
    matches!(
        header,
        [git, index, from, to]
            if git.starts_with("diff --git a/")
                && index.starts_with("index ")
                && index.ends_with(" 100644")
                && from.starts_with("--- a/")
                && to.starts_with("+++ b/")
    )
}

/// `fn <Name>Entry(` at the start of a line: the Tool's entry, which is a
/// free function at the crate root.
pub fn is_entry_line(line: &str) -> bool {
    line.strip_prefix("fn ")
        .and_then(|rest| rest.split_once('('))
        .is_some_and(|(name, _)| {
            name.strip_suffix("Entry").is_some_and(|key| {
                !key.is_empty() && key.chars().all(|c| c.is_ascii_alphanumeric())
            })
        })
}
