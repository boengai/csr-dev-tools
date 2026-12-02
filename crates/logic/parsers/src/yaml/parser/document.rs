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
