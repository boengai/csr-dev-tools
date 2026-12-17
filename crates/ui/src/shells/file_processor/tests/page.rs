//! What a render draws, read from its edits and its templates.

use dioxus::core::{
    AttributeValue, ElementId, Template, TemplateAttribute, TemplateNode, WriteMutations,
};
use dioxus::prelude::*;

/// What a render draws: the attributes of its elements and its text, from the
/// templates (what never varies) and from the edits (what does).
#[derive(Default)]
pub(crate) struct Page {
    attributes: Vec<(&'static str, String)>,
    pub(in crate::shells::file_processor) texts: Vec<String>,
}

impl Page {
    /// The values `name` is set to, in the order drawn.
    pub(in crate::shells::file_processor) fn attribute(&self, name: &str) -> Vec<String> {
        self.attributes
            .iter()
            .filter(|(set, _)| *set == name)
            .map(|(_, value)| value.clone())
            .collect()
    }

    pub(in crate::shells::file_processor) fn has_text(&self, text: &str) -> bool {
        self.texts.iter().any(|shown| shown == text)
    }
}

fn walk(node: &TemplateNode, page: &mut Page) {
    match node {
        TemplateNode::Element {
            attrs, children, ..
        } => {
            for attr in *attrs {
                if let TemplateAttribute::Static { name, value, .. } = attr {
                    page.attributes.push((name, (*value).to_owned()));
                }
            }
            for child in *children {
                walk(child, page);
            }
        }
        TemplateNode::Text { text } => page.texts.push((*text).to_owned()),
        TemplateNode::Dynamic { .. } => {}
    }
}

impl WriteMutations for Page {
    fn load_template(&mut self, template: Template, _: usize, _: ElementId) {
        for root in template.roots {
            walk(root, self);
        }
    }

    fn set_attribute(
        &mut self,
        name: &'static str,
        _: Option<&'static str>,
        value: &AttributeValue,
        _: ElementId,
    ) {
        if let AttributeValue::Text(text) = value {
            self.attributes.push((name, text.clone()));
        }
    }

    fn create_text_node(&mut self, value: &str, _: ElementId) {
        self.texts.push(value.to_owned());
    }

    fn append_children(&mut self, _: ElementId, _: usize) {}
    fn assign_node_id(&mut self, _: &'static [u8], _: ElementId) {}
    fn create_placeholder(&mut self, _: ElementId) {}
    fn replace_node_with(&mut self, _: ElementId, _: usize) {}
    fn replace_placeholder_with_nodes(&mut self, _: &'static [u8], _: usize) {}
    fn insert_nodes_after(&mut self, _: ElementId, _: usize) {}
    fn insert_nodes_before(&mut self, _: ElementId, _: usize) {}
    fn set_node_text(&mut self, value: &str, _: ElementId) {
        self.texts.push(value.to_owned());
    }
    fn create_event_listener(&mut self, _: &'static str, _: ElementId) {}
    fn remove_event_listener(&mut self, _: &'static str, _: ElementId) {}
    fn remove_node(&mut self, _: ElementId) {}
    fn push_root(&mut self, _: ElementId) {}
}

/// What `app`, given `props`, draws.
pub(in crate::shells::file_processor) fn page<P: Clone + 'static>(
    app: fn(P) -> Element,
    props: P,
) -> Page {
    let mut page = Page::default();
    VirtualDom::new_with_props(app, props).rebuild(&mut page);
    page
}
