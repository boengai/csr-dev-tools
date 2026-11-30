//! A test-only DOM. It plays a `VirtualDom`'s edits into a tree, the way the
//! browser's interpreter does, so a test can see where a node landed: the
//! edit list alone says what was drawn, not under which parent.

use std::collections::HashMap;

use dioxus::core::{
    AttributeValue, ElementId, Template, TemplateAttribute, TemplateNode, WriteMutations,
};

pub(crate) mod click;

/// The node `ElementId(0)` names: the element the app mounts into.
pub(crate) const ROOT: usize = 0;

enum Kind {
    Element(&'static str),
    Text(String),
    Placeholder,
}

struct Node {
    kind: Kind,
    attributes: Vec<(&'static str, String)>,
    children: Vec<usize>,
    parent: Option<usize>,
}

pub(crate) struct Dom {
    nodes: Vec<Node>,
    ids: HashMap<usize, usize>,
    stack: Vec<usize>,
}

impl Dom {
    pub(crate) fn new() -> Self {
        let mut dom = Self {
            nodes: Vec::new(),
            ids: HashMap::new(),
            stack: Vec::new(),
        };
        let root = dom.add(Kind::Element("div"));
        dom.ids.insert(0, root);
        dom
    }

    /// The elements under `node`, in order, as `Element.children` lists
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

    /// The `ElementId` the `VirtualDom` last gave `node`, if any.
    pub(crate) fn id(&self, node: usize) -> Option<usize> {
        self.ids
            .iter()
            .filter(|&(_, &named)| named == node)
            .map(|(&id, _)| id)
            .max()
    }

    fn add(&mut self, kind: Kind) -> usize {
        self.nodes.push(Node {
            kind,
            attributes: Vec::new(),
            children: Vec::new(),
            parent: None,
        });
        self.nodes.len() - 1
    }

    fn clone_template(&mut self, template: &TemplateNode) -> usize {
        match template {
            TemplateNode::Element {
                tag,
                attrs,
                children,
                ..
            } => {
                let node = self.add(Kind::Element(tag));
                for attribute in *attrs {
                    if let TemplateAttribute::Static { name, value, .. } = attribute {
                        self.set(node, name, (*value).to_owned());
                    }
                }
                for child in *children {
                    let child = self.clone_template(child);
                    self.adopt(node, child);
                }
                node
            }
            TemplateNode::Text { text } => self.add(Kind::Text((*text).to_owned())),
            TemplateNode::Dynamic { .. } => self.add(Kind::Placeholder),
        }
    }

    fn set(&mut self, node: usize, name: &'static str, value: String) {
        let attributes = &mut self.nodes[node].attributes;
        attributes.retain(|(key, _)| *key != name);
        attributes.push((name, value));
    }

    fn adopt(&mut self, parent: usize, child: usize) {
        self.nodes[child].parent = Some(parent);
        self.nodes[parent].children.push(child);
    }

    fn node(&self, id: ElementId) -> usize {
        self.ids[&id.0]
    }

    /// The node `path` leads to: child indexes down from the template root
    /// on top of the stack (dioxus-core drops the root's own index).
    fn at_path(&self, path: &[u8]) -> usize {
        let top = self.stack[self.stack.len() - 1];
        path.iter().fold(top, |node, &step| {
            self.nodes[node].children[usize::from(step)]
        })
    }

    /// Takes the top `m` nodes off the stack, each out of its parent: every
    /// edit that pops then inserts them, and inserting moves a node.
    fn pop(&mut self, m: usize) -> Vec<usize> {
        let nodes = self.stack.split_off(self.stack.len() - m);
        for &node in &nodes {
            self.detach(node);
        }
        nodes
    }

    fn detach(&mut self, node: usize) -> Option<(usize, usize)> {
        let parent = self.nodes[node].parent.take()?;
        let siblings = &mut self.nodes[parent].children;
        let position = siblings.iter().position(|&sibling| sibling == node)?;
        siblings.remove(position);
        Some((parent, position))
    }

    fn insert(&mut self, parent: usize, position: usize, new: Vec<usize>) {
        for &node in &new {
            self.nodes[node].parent = Some(parent);
        }
        self.nodes[parent].children.splice(position..position, new);
    }

    /// Puts `new` where `old` was, or where `old` was plus `offset`.
    fn place(&mut self, old: usize, new: Vec<usize>, remove: bool, offset: usize) {
        let parent = self.nodes[old]
            .parent
            .expect("a replaced node has a parent");
        let position = self.nodes[parent]
            .children
            .iter()
            .position(|&sibling| sibling == old)
            .expect("a node is among its parent's children");
        if remove {
            self.detach(old);
        }
        self.insert(parent, position + offset, new);
    }
}

impl WriteMutations for Dom {
    fn append_children(&mut self, id: ElementId, m: usize) {
        let new = self.pop(m);
        let parent = self.node(id);
        let end = self.nodes[parent].children.len();
        self.insert(parent, end, new);
    }

    fn assign_node_id(&mut self, path: &'static [u8], id: ElementId) {
        let node = self.at_path(path);
        self.ids.insert(id.0, node);
    }

    fn create_placeholder(&mut self, id: ElementId) {
        let node = self.add(Kind::Placeholder);
        self.ids.insert(id.0, node);
        self.stack.push(node);
    }

    fn create_text_node(&mut self, value: &str, id: ElementId) {
        let node = self.add(Kind::Text(value.to_owned()));
        self.ids.insert(id.0, node);
        self.stack.push(node);
    }

    fn load_template(&mut self, template: Template, index: usize, id: ElementId) {
        let node = self.clone_template(&template.roots[index]);
        self.ids.insert(id.0, node);
        self.stack.push(node);
    }

    fn replace_node_with(&mut self, id: ElementId, m: usize) {
        let new = self.pop(m);
        let old = self.node(id);
        self.place(old, new, true, 0);
    }

    fn replace_placeholder_with_nodes(&mut self, path: &'static [u8], m: usize) {
        let new = self.pop(m);
        let old = self.at_path(path);
        self.place(old, new, true, 0);
    }

    fn insert_nodes_after(&mut self, id: ElementId, m: usize) {
        let new = self.pop(m);
        let old = self.node(id);
        self.place(old, new, false, 1);
    }

    fn insert_nodes_before(&mut self, id: ElementId, m: usize) {
        let new = self.pop(m);
        let old = self.node(id);
        self.place(old, new, false, 0);
    }

    fn set_attribute(
        &mut self,
        name: &'static str,
        _ns: Option<&'static str>,
        value: &AttributeValue,
        id: ElementId,
    ) {
        let node = self.node(id);
        let value = match value {
            AttributeValue::Text(text) => text.clone(),
            AttributeValue::Float(number) => number.to_string(),
            AttributeValue::Int(number) => number.to_string(),
            AttributeValue::Bool(flag) => flag.to_string(),
            AttributeValue::None => {
                self.nodes[node].attributes.retain(|(key, _)| *key != name);
                return;
            }
            AttributeValue::Listener(_) | AttributeValue::Any(_) => return,
        };
        self.set(node, name, value);
    }

    fn set_node_text(&mut self, value: &str, id: ElementId) {
        let node = self.node(id);
        self.nodes[node].kind = Kind::Text(value.to_owned());
    }

    fn create_event_listener(&mut self, _name: &'static str, _id: ElementId) {}

    fn remove_event_listener(&mut self, _name: &'static str, _id: ElementId) {}

    fn remove_node(&mut self, id: ElementId) {
        let node = self.node(id);
        self.detach(node);
    }

    fn push_root(&mut self, id: ElementId) {
        let node = self.node(id);
        self.stack.push(node);
    }
}

#[cfg(test)]
mod tests {
    use dioxus::core::{AttributeValue, ElementId, Template, TemplateNode, WriteMutations};

    use super::{Dom, ROOT};

    static SPAN: Template = Template {
        roots: &[TemplateNode::Element {
            tag: "span",
            namespace: None,
            attrs: &[],
            children: &[],
        }],
        node_paths: &[],
        attr_paths: &[],
    };

    fn ids(dom: &Dom) -> Vec<String> {
        dom.elements(ROOT)
            .into_iter()
            .map(|node| dom.describe(node))
            .collect()
    }

    /// Inserting a node that is already in the tree moves it, as in the DOM.
    #[test]
    fn a_pushed_root_moves_rather_than_copies() {
        let mut dom = Dom::new();
        for (id, name) in [(1, "a"), (2, "b")] {
            dom.load_template(SPAN, 0, ElementId(id));
            dom.set_attribute(
                "id",
                None,
                &AttributeValue::Text(name.to_owned()),
                ElementId(id),
            );
        }
        dom.append_children(ElementId(0), 2);
        assert_eq!(ids(&dom), ["span#a", "span#b"]);

        dom.push_root(ElementId(1));
        dom.insert_nodes_after(ElementId(2), 1);

        assert_eq!(ids(&dom), ["span#b", "span#a"]);
    }
}
