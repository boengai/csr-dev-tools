//! Whitespace: in the text that is read, and in the Markdown that is written.

pub(super) fn ensure_newline(out: &mut String) {
    if !out.is_empty() && !out.ends_with('\n') {
        out.push('\n');
    }
}

pub(super) fn ensure_blank_line(out: &mut String) {
    ensure_newline(out);
    if !out.is_empty() && !out.ends_with("\n\n") {
        out.push('\n');
    }
}

/// Each run of ASCII whitespace becomes one space.
pub(super) fn collapse_whitespace(text: &str) -> String {
    let mut result = String::with_capacity(text.len());
    let mut in_run = false;
    for c in text.chars() {
        let space = c.is_ascii_whitespace();
        if !space {
            result.push(c);
        } else if !in_run {
            result.push(' ');
        }
        in_run = space;
    }
    result
}

/// Trims every line's end, keeps at most one blank line in a row, and ends
/// non-empty output with one line end.
pub(super) fn clean_output(markdown: &str) -> String {
    let mut result = String::new();
    let mut after_blank = false;
    for line in markdown.lines().map(str::trim_end) {
        if !(line.is_empty() && after_blank) {
            result.push_str(line);
            result.push('\n');
        }
        after_blank = line.is_empty();
    }
    let trimmed = result.trim();
    if trimmed.is_empty() {
        String::new()
    } else {
        format!("{trimmed}\n")
    }
}
