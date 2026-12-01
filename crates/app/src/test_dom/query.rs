//! What a test reads from the test DOM: elements, text and attributes.

use super::{Dom, Kind};

impl Dom {
    /// them: no text, and no placeholder, which dioxus-web draws as a comment.
    pub(crate) fn elements(&self, node: usize) -> Vec<usize> {
        self.nodes[node]
            .children
            .iter()
            .copied()
            .filter(|&child| matches!(self.nodes[child].kind, Kind::Element(_)))
            .collect()
    }

    /// `tag#id`, or `tag[role=…]` for an element with a role and no id, or
    /// `#text` and `#comment`.
    pub(crate) fn describe(&self, node: usize) -> String {
        match &self.nodes[node].kind {
            Kind::Element(tag) => {
                match (self.attribute(node, "id"), self.attribute(node, "role")) {
                    (Some(id), _) => format!("{tag}#{id}"),
                    (None, Some(role)) => format!("{tag}[role={role}]"),
                    (None, None) => (*tag).to_owned(),
                }
            }
            Kind::Text(_) => "#text".to_owned(),
            Kind::Placeholder => "#comment".to_owned(),
        }
    }

    pub(crate) fn attribute(&self, node: usize, name: &str) -> Option<&str> {
        self.nodes[node]
            .attributes
            .iter()
            .find(|(key, _)| *key == name)
            .map(|(_, value)| value.as_str())
    }

    /// How many text nodes under `node`, itself included, hold exactly
    /// `text`.
    pub(crate) fn count_text(&self, node: usize, text: &str) -> usize {
        let own = usize::from(matches!(&self.nodes[node].kind, Kind::Text(value) if value == text));
        own + self.nodes[node]
            .children
            .iter()
            .map(|&child| self.count_text(child, text))
            .sum::<usize>()
    }

    /// The first `tag` element under `node`, itself included, in document order.
    pub(crate) fn find(&self, node: usize, tag: &str) -> Option<usize> {
        if matches!(self.nodes[node].kind, Kind::Element(name) if name == tag) {
            return Some(node);
        }
        self.nodes[node]
            .children
            .iter()
            .find_map(|&child| self.find(child, tag))
    }

    /// The first `<button>` under `node` named by its text, `name`, as
    /// `getByRole('button', { name })` finds it.
    pub(crate) fn button(&self, node: usize, name: &str) -> Option<usize> {
        if matches!(self.nodes[node].kind, Kind::Element("button"))
            && self.count_text(node, name) > 0
        {
            return Some(node);
        }
        self.nodes[node]
            .children
            .iter()
            .find_map(|&child| self.button(child, name))
    }

    /// The first `<button>` under `node` named by its `aria-label`, as
    /// `getByRole(button, { name })` finds an icon-only button.
    pub(crate) fn labelled_button(&self, node: usize, label: &str) -> Option<usize> {
        if matches!(self.nodes[node].kind, Kind::Element("button"))
            && self.attribute(node, "aria-label") == Some(label)
        {
            return Some(node);
        }
        self.nodes[node]
            .children
            .iter()
            .find_map(|&child| self.labelled_button(child, label))
    }

    /// The `ElementId` the `VirtualDom` last gave `node`, if any.
    pub(super) fn id(&self, node: usize) -> Option<usize> {
        self.ids
            .iter()
            .filter(|&(_, &named)| named == node)
            .map(|(&id, _)| id)
            .max()
    }
}
