//! The namespaces in scope: each prefix's URIs, innermost last, so a prefix is
//! looked up in one step however deep the document or long its declarations.

use std::collections::HashMap;

use super::XML_NAMESPACE;

#[derive(Default)]
pub(super) struct Scopes<'a> {
    /// The URIs each prefix has been given by the open elements, `""` for none.
    bound: HashMap<&'a str, Vec<&'a str>>,
    /// The prefixes each open element declares.
    declared: Vec<Vec<&'a str>>,
}

impl<'a> Scopes<'a> {
    /// An element opens, declaring `declarations`: a prefix and its URI.
    pub(super) fn open(&mut self, declarations: Vec<(&'a str, &'a str)>) {
        let mut prefixes = Vec::with_capacity(declarations.len());
        for (prefix, uri) in declarations {
            self.bound.entry(prefix).or_default().push(uri);
            prefixes.push(prefix);
        }
        self.declared.push(prefixes);
    }

    /// The innermost open element closes.
    pub(super) fn close(&mut self) {
        for prefix in self.declared.pop().unwrap_or_default() {
            if let Some(uris) = self.bound.get_mut(prefix) {
                uris.pop();
            }
        }
    }

    /// The URI a prefix stands for here, `""` being the default namespace.
    pub(super) fn namespace(&self, prefix: &str) -> Option<&'a str> {
        if prefix == "xml" {
            return Some(XML_NAMESPACE);
        }
        self.bound.get(prefix)?.last().copied()
    }
}
