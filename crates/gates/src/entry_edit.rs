//! The one edit the `app(home)` PR may make in a default widget's Tool: its
//! entry function becomes `pub` (`docs/quality/gates.md` → "PR kinds"). The path
//! check sees file names, so this reads the diff itself.

/// Whether `diff` (`git diff -U0` of one file) changes exactly one line, and
/// that line only by the word `pub ` before an entry function: the line it
/// removes begins `fn ` and the line it adds is that very line with `pub `
/// in front. An added or removed line besides it, a second hunk, a different
/// function, a rename or a changed signature is not that edit.
pub fn is_pub_only(diff: &str) -> bool {
    let mut removed = Vec::new();
    let mut added = Vec::new();
    let mut hunks = 0;
    for line in diff.lines() {
        if line.starts_with("@@") {
            hunks += 1;
        } else if hunks > 0 {
            // Before the first hunk is the header: `diff --git`, `index`, `---`, `+++`.
            if let Some(text) = line.strip_prefix('-') {
                removed.push(text);
            } else if let Some(text) = line.strip_prefix('+') {
                added.push(text);
            }
        }
    }
    let (&[old], &[new]) = (removed.as_slice(), added.as_slice()) else {
        return false;
    };
    hunks == 1
        && old.starts_with("fn ")
        && old.contains("Entry(")
        && new.strip_prefix("pub ") == Some(old)
}
