//! What is escaped, and what is cut out of raw HTML blocks.
//!
//! The raw HTML passes work on the text, not on a parsed document, and they do
//! not catch everything. Their output must be sanitized again before it is
//! inserted into a page.

mod attributes;
mod tags;

pub(crate) fn escape_html(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#x27;"),
            _ => out.push(c),
        }
    }
    out
}

fn is_dangerous_uri(lowercase: &str) -> bool {
    lowercase.starts_with("javascript:") || lowercase.starts_with("data:")
}

/// A Markdown link or image target: `#` in place of a `javascript:` or `data:`
/// one.
pub(crate) fn sanitize_url(url: &str) -> String {
    if is_dangerous_uri(&url.trim().to_lowercase()) {
        "#".to_string()
    } else {
        url.to_string()
    }
}

/// Cuts dangerous elements, event handlers and `javascript:` and `data:` URIs
/// out of a raw HTML block. The passes run in this order, so that a later one
/// sees what an earlier one left behind.
pub(crate) fn sanitize_html(html: &str) -> String {
    let mut result = html.to_string();
    for tag in ["script", "iframe", "object", "form", "svg"] {
        result = tags::strip_with_content(&result, tag);
        // A removal can join the text around it into a new opening tag.
        result = tags::strip_opening(&result, tag);
    }
    for tag in ["embed", "base", "meta"] {
        result = tags::strip_opening(&result, tag);
        result = tags::strip_closing(&result, tag);
    }
    result = attributes::strip_event_handlers(&result);
    attributes::neuter_dangerous_uris(&result)
}

/// A text and its lowercase copy, which the passes search.
///
/// Both are indexed with the same offsets. They stop lining up after a
/// character whose lowercase is longer (`İ` becomes two), and the cuts then
/// land in the wrong place. The output is kept as it was before the split.
struct Source {
    chars: Vec<char>,
    lowercase: Vec<char>,
}

impl Source {
    fn new(text: &str) -> Self {
        Self {
            chars: text.chars().collect(),
            lowercase: text.to_lowercase().chars().collect(),
        }
    }

    /// Whether the lowercase copy reads `pattern` (ASCII) at `at`, within the
    /// text's own length.
    fn reads(&self, at: usize, pattern: &str) -> bool {
        let end = at + pattern.len();
        end <= self.chars.len()
            && self
                .lowercase
                .get(at..end)
                .is_some_and(|found| found.iter().copied().eq(pattern.chars()))
    }

    /// The first offset at or after `from` whose character `stops`, or the
    /// text's length.
    fn find(&self, from: usize, stops: impl Fn(char) -> bool) -> usize {
        let tail = self.chars.get(from..).unwrap_or_default();
        tail.iter()
            .position(|&c| stops(c))
            .map_or(self.chars.len(), |found| from + found)
    }

    /// The offset after the first `mark` at or after `from`, or the text's
    /// length.
    fn after(&self, from: usize, mark: char) -> usize {
        let tail = self.chars.get(from..).unwrap_or_default();
        tail.iter()
            .position(|&c| c == mark)
            .map_or(self.chars.len(), |found| from + found + 1)
    }

    /// The text without its cuts. Where `cut` returns an offset, everything up
    /// to it is replaced by what `cut` wrote. It is asked at every offset
    /// outside a cut, in order.
    fn rewrite(&self, mut cut: impl FnMut(usize, &mut String) -> Option<usize>) -> String {
        let mut out = String::new();
        let mut resume = 0;
        for (at, &c) in self.chars.iter().enumerate() {
            if at < resume {
                continue;
            }
            match cut(at, &mut out) {
                Some(end) => resume = end,
                None => out.push(c),
            }
        }
        out
    }
}
