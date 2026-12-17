//! The document the engine last refused, so that editing the expression over
//! it does not have it parsed again, as `main`'s `createCachedJsonParser` keeps
//! a failure.

/// A document and why it was refused.
#[derive(Debug, Default)]
pub struct Refused(Option<(String, String)>);

impl Refused {
    /// Why `document` was refused, if it was the last one refused.
    pub fn why(&self, document: &str) -> Option<&str> {
        self.0
            .as_ref()
            .filter(|(refused, _)| refused == document)
            .map(|(_, why)| why.as_str())
    }

    pub fn keep(&mut self, document: &str, why: &str) {
        self.0 = Some((document.to_owned(), why.to_owned()));
    }

    pub fn clear(&mut self) {
        self.0 = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_same_document_is_refused_again_and_another_is_not() {
        let mut refused = Refused::default();
        assert_eq!(refused.why("{"), None);
        refused.keep("{", "Unexpected end of JSON input");
        assert_eq!(refused.why("{"), Some("Unexpected end of JSON input"));
        assert_eq!(refused.why("{ "), None, "the text itself, not trimmed");
        refused.keep("[", "other");
        assert_eq!(refused.why("{"), None, "only the last one");
        refused.clear();
        assert_eq!(refused.why("["), None);
    }
}
