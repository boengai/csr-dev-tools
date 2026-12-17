//! The `class` of every element a render puts on the page: the ones that never
//! change sit in the render's templates and in no edit.
//!
//! Under `tests/`, which the copied-code gate leaves out: a trait impl that has
//! to name every method looks like a copy of any other.

use dioxus::core::{
    AttributeValue, ElementId, Template, TemplateAttribute, TemplateNode, WriteMutations,
};
use dioxus::prelude::*;

#[derive(Default)]
struct Classes(Vec<String>);

fn walk(node: &TemplateNode, found: &mut Classes) {
    if let TemplateNode::Element {
        attrs, children, ..
    } = node
    {
        for attr in *attrs {
            if let TemplateAttribute::Static {
                name: "class",
                value,
                ..
            } = attr
            {
                found.0.push((*value).to_owned());
            }
        }
        children.iter().for_each(|child| walk(child, found));
    }
}

impl WriteMutations for Classes {
    fn load_template(&mut self, template: Template, index: usize, _: ElementId) {
        if let Some(root) = template.roots.get(index) {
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
        if let ("class", AttributeValue::Text(value)) = (name, value) {
            self.0.push(value.clone());
        }
    }

    fn append_children(&mut self, _: ElementId, _: usize) {}
    fn assign_node_id(&mut self, _: &'static [u8], _: ElementId) {}
    fn create_placeholder(&mut self, _: ElementId) {}
    fn create_text_node(&mut self, _: &str, _: ElementId) {}
    fn replace_node_with(&mut self, _: ElementId, _: usize) {}
    fn replace_placeholder_with_nodes(&mut self, _: &'static [u8], _: usize) {}
    fn insert_nodes_after(&mut self, _: ElementId, _: usize) {}
    fn insert_nodes_before(&mut self, _: ElementId, _: usize) {}
    fn set_node_text(&mut self, _: &str, _: ElementId) {}
    fn create_event_listener(&mut self, _: &'static str, _: ElementId) {}
    fn remove_event_listener(&mut self, _: &'static str, _: ElementId) {}
    fn remove_node(&mut self, _: ElementId) {}
    fn push_root(&mut self, _: ElementId) {}
}

/// The classes of the elements `app`'s first render puts on the page.
pub(super) fn classes(app: fn() -> Element) -> Vec<String> {
    let mut found = Classes::default();
    VirtualDom::new(app).rebuild(&mut found);
    found.0
}
