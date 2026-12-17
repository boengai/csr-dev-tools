//! What a render's templates hold: the tags, the text and the attributes that
//! never change, which are in no edit. A template is cloned into the page, so
//! the edits alone name no tag.
//!
//! Under `tests/`, which the copied-code gate leaves out: a trait impl that
//! has to name every method looks like a copy of any other.

use dioxus::core::{
    AttributeValue, ElementId, Template, TemplateAttribute, TemplateNode, WriteMutations,
};
use dioxus::prelude::*;

/// The element tags, text and fixed attributes of the templates a render loads,
/// in the order it loads them.
#[derive(Default)]
pub(crate) struct Templates {
    pub(crate) tags: Vec<&'static str>,
    pub(crate) texts: Vec<&'static str>,
    pub(crate) attributes: Vec<(&'static str, &'static str)>,
    /// What the render sets by edit rather than by template: the attributes
    /// that vary, as text, and the text of its dynamic nodes.
    pub(crate) set: Vec<(&'static str, String)>,
    pub(crate) written: Vec<String>,
}

impl Templates {
    /// Whether one class list of the render, fixed or set by an edit, holds `wanted`.
    pub(crate) fn has_class(&self, wanted: &str) -> bool {
        let fixed = self
            .attributes
            .iter()
            .filter(|(name, _)| *name == "class")
            .map(|(_, value)| *value);
        let varying = self
            .set
            .iter()
            .filter(|(name, _)| *name == "class")
            .map(|(_, value)| value.as_str());
        fixed
            .chain(varying)
            .any(|list| list.split_whitespace().any(|class| class == wanted))
    }
}

fn walk(node: &TemplateNode, found: &mut Templates) {
    match node {
        TemplateNode::Text { text } => found.texts.push(text),
        TemplateNode::Element {
            tag,
            attrs,
            children,
            ..
        } => {
            found.tags.push(tag);
            for attr in *attrs {
                if let TemplateAttribute::Static { name, value, .. } = attr {
                    found.attributes.push((name, value));
                }
            }
            for child in *children {
                walk(child, found);
            }
        }
        TemplateNode::Dynamic { .. } => {}
    }
}

impl WriteMutations for Templates {
    /// Only the root loaded: a template with several roots is cloned one at a time.
    fn load_template(&mut self, template: Template, index: usize, _: ElementId) {
        if let Some(root) = template.roots.get(index) {
            walk(root, self);
        }
    }

    fn append_children(&mut self, _: ElementId, _: usize) {}
    fn assign_node_id(&mut self, _: &'static [u8], _: ElementId) {}
    fn create_placeholder(&mut self, _: ElementId) {}
    fn create_text_node(&mut self, text: &str, _: ElementId) {
        self.written.push(text.to_owned());
    }
    fn replace_node_with(&mut self, _: ElementId, _: usize) {}
    fn replace_placeholder_with_nodes(&mut self, _: &'static [u8], _: usize) {}
    fn insert_nodes_after(&mut self, _: ElementId, _: usize) {}
    fn insert_nodes_before(&mut self, _: ElementId, _: usize) {}
    fn set_attribute(
        &mut self,
        name: &'static str,
        _: Option<&'static str>,
        value: &AttributeValue,
        _: ElementId,
    ) {
        self.set.push((
            name,
            match value {
                AttributeValue::Text(text) => text.clone(),
                AttributeValue::Bool(on) => on.to_string(),
                _ => "none".to_owned(),
            },
        ));
    }
    fn set_node_text(&mut self, text: &str, _: ElementId) {
        self.written.push(text.to_owned());
    }
    fn create_event_listener(&mut self, _: &'static str, _: ElementId) {}
    fn remove_event_listener(&mut self, _: &'static str, _: ElementId) {}
    fn remove_node(&mut self, _: ElementId) {}
    fn push_root(&mut self, _: ElementId) {}
}

/// The templates `app`'s first render loads.
pub(crate) fn templates(app: fn() -> Element) -> Templates {
    let mut found = Templates::default();
    VirtualDom::new(app).rebuild(&mut found);
    found
}
