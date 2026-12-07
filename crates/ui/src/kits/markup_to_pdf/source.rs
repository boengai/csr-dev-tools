//! What is checked on the page before the worker is called, as `main`'s
//! `compileHtmlToPdf` and `compileMarkdownToPdf` check it: the worker would
//! check too, but only once its wasm, megabytes of it, has loaded.

use crate::text::trim_js;

/// A Tool's source as the Markdown the worker compiles, or why there is none.
pub type ToMarkdown = fn(&str) -> Result<String, String>;

/// `main`'s `MAX_HTML_INPUT_BYTES` and `MAX_MD_INPUT_BYTES`, which `main`
/// compares with a string's `length`: UTF-16 units, whatever the name says.
const MAX_UNITS: usize = 256 * 1024;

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
    // No text has more UTF-16 units than UTF-8 bytes, so a short one is not counted.
    if text.len() <= MAX_UNITS {
        return Ok(());
    }
    let units = text.encode_utf16().count();
    if units <= MAX_UNITS {
        return Ok(());
    }
    Err(format!(
        "Input too large ({units} bytes). Maximum is {MAX_UNITS} bytes."
    ))
}
