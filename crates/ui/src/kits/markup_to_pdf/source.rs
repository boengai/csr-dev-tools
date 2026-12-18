//! What is checked on the page before the worker is called, as `main`'s
//! `compileHtmlToPdf` and `compileMarkdownToPdf` check it: the worker would
//! check too, but only once its wasm, megabytes of it, has loaded.

use crate::shells::comparator::thousands;
use crate::text::trim_js;

/// A Tool's source as the Markdown the worker compiles, or why there is none.
pub type ToMarkdown = fn(&str) -> Result<String, String>;

/// The most a source or its Markdown holds, in characters (Unicode scalar
/// values), as the worker counts them too (`worker-typst`, `request.rs`, which
/// says why it is not bytes, #905).
const MAX_CHARS: usize = 256 * 1024;

/// Nothing but what JavaScript's `trim` removes: `main`'s empty input.
pub(super) fn is_blank(text: &str) -> bool {
    trim_js(text).is_empty()
}

/// The Markdown to compile for `source`, or `None` when there is nothing to
/// compile. The source is checked, then converted, then the Markdown is checked.
pub(super) fn markdown_of(source: &str, to_markdown: ToMarkdown) -> Result<Option<String>, String> {
    if is_blank(source) {
        return Ok(None);
    }
    within_limit(source)?;
    let markdown = to_markdown(source)?;
    if is_blank(&markdown) {
        return Ok(None);
    }
    within_limit(&markdown)?;
    Ok(Some(markdown))
}

fn within_limit(text: &str) -> Result<(), String> {
    // A character is at least a byte, so a text of that many bytes needs no count.
    if text.len() <= MAX_CHARS {
        return Ok(());
    }
    let characters = text.chars().count();
    if characters <= MAX_CHARS {
        return Ok(());
    }
    Err(format!(
        "Input too large ({} characters). Maximum is {} characters.",
        thousands(characters),
        thousands(MAX_CHARS)
    ))
}
