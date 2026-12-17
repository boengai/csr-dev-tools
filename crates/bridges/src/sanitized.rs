/// Sanitised markup (`CONTEXT.md`): HTML or SVG that a sanitising Bridge
/// facade returned, and the only markup a Tool may render as raw HTML.
/// Only this crate can make one (ADR-0033 §2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SanitizedMarkup(String);

impl SanitizedMarkup {
    /// `markup` is what a sanitiser returned, or empty.
    pub(crate) fn new(markup: String) -> Self {
        Self(markup)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}
