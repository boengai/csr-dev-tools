//! Document markers: `---` starts a document and `...` ends one.

/// A `---` or `...` line, which may carry a comment after a space.
pub(super) fn is_document_marker(line: &str) -> bool {
    let Some(rest) = line
        .strip_prefix("---")
        .or_else(|| line.strip_prefix("..."))
    else {
        return false;
    };
    let rest = rest.trim();
    rest.is_empty()
        || (rest.starts_with('#')
            && line
                .get(3..)
                .is_some_and(|after| after.starts_with([' ', '\t'])))
}

/// The first line, ending at LF, CR or CRLF (YAML accepts all three).
pub(super) fn first_line(input: &str) -> &str {
    input.split(['\n', '\r']).next().unwrap_or(input)
}

/// Whether a line after a root flow collection ends its document. A `...`
/// marker ends it, and a `---` marker starts the next one, whether or not that
/// document's content shares the line (`--- [2]`).
pub(super) fn ends_document(line: &str) -> bool {
    is_document_marker(line)
        || line
            .strip_prefix("---")
            .is_some_and(|rest| rest.starts_with([' ', '\t']))
}

/// The text after any leading blank and comment lines and up to `max_markers`
/// `---` lines.
pub(super) fn skip_leading_markers(input: &str, max_markers: usize) -> &str {
    let mut rest = input;
    let mut markers = 0;
    loop {
        let trimmed = rest.trim_start();
        let line = first_line(trimmed);
        let after = trimmed.get(line.len()..).unwrap_or_default();
        if line.starts_with('#') {
            rest = after;
        } else if markers < max_markers && line.starts_with("---") && is_document_marker(line) {
            markers += 1;
            rest = after;
        } else {
            return trimmed;
        }
    }
}

/// Is there nothing but whitespace and comments in `text`?
pub(super) fn only_blank_or_comments(text: &str) -> bool {
    text.split(['\n', '\r'])
        .all(|line| line.trim().is_empty() || line.trim_start().starts_with('#'))
}

/// `input` without the `%YAML`/`%TAG` directives (and the comments among them)
/// that lead to a `---` line. Directives that no `---` follows are left in, so
/// `%a: 1` is still a key.
pub(super) fn skip_directives(input: &str) -> &str {
    let mut rest = input;
    let mut directives = false;
    loop {
        let line = first_line(rest);
        let after = rest.get(line.len()..).unwrap_or_default();
        let after = after
            .strip_prefix("\r\n")
            .or_else(|| after.strip_prefix(['\n', '\r']))
            .unwrap_or(after);
        if is_directive(line) {
            directives = true;
        } else if directives && line.starts_with("---") && ends_document(line) {
            return rest;
        } else if !(line.trim().is_empty() || line.trim_start().starts_with('#')) {
            return input;
        }
        if after.len() == rest.len() {
            return input;
        }
        rest = after;
    }
}

/// A `%NAME ...` line. `%a: 1` is a key, not a directive.
fn is_directive(line: &str) -> bool {
    line.split_whitespace()
        .next()
        .is_some_and(|name| name.len() > 1 && name.starts_with('%') && !name.ends_with(':'))
}

/// Whether one of the `directives` (the text `skip_directives` took off) is a
/// `%TAG`: its handles would be written without their declaration, which no
/// reader could resolve.
pub(super) fn declares_tags(directives: &str) -> bool {
    directives
        .lines()
        .any(|line| line.split_whitespace().next() == Some("%TAG"))
}

/// `marker` is a `---` or `...` line that ends the document this reader holds.
/// It may be followed by nothing (a bare `...` ends a document, and a bare `---`
/// starts an empty one). Anything else is a second document, or content after
/// the end of the first, which the reader would drop.
pub(super) fn check_tail(marker: &str, nothing_follows: bool) -> Result<(), String> {
    if nothing_follows && is_document_marker(marker) {
        Ok(())
    } else if marker.starts_with("...") {
        Err("content after the document end marker `...` is not supported".into())
    } else {
        Err("multiple documents are not supported, a second document starts at `---`".into())
    }
}

/// The start of `line`, quoted, for an error message.
pub(super) fn snippet(line: &str) -> String {
    const LONGEST: usize = 40;
    let line = line.trim();
    if line.chars().count() > LONGEST {
        let head: String = line.chars().take(LONGEST).collect();
        format!("\"{head}...\"")
    } else {
        format!("\"{line}\"")
    }
}
