//! What a render of the whole Tool for a state puts on the page: the text,
//! the attributes and the tags of its templates, with what it sets besides.

use dioxus::core::{
    AttributeValue, ElementId, Template, TemplateAttribute, TemplateNode, WriteMutations,
};

use super::*;
use crate::viewer::{Outcome, read};

/// The state a render is made for.
#[derive(Clone, Default, PartialEq)]
pub(super) struct Args {
    pub(super) sdl: String,
    pub(super) outcome: Outcome,
    pub(super) fault: Option<String>,
    pub(super) filter: String,
    pub(super) selected: Option<String>,
}

impl Args {
    /// A state that has read `sdl`.
    pub(super) fn reading(sdl: &str) -> Self {
        Self {
            sdl: sdl.to_owned(),
            outcome: read(sdl),
            ..Self::default()
        }
    }

    pub(super) fn selecting(mut self, name: &str) -> Self {
        self.selected = Some(name.to_owned());
        self
    }

    pub(super) fn filtering(mut self, filter: &str) -> Self {
        filter.clone_into(&mut self.filter);
        self
    }
}

/// What a render wrote, in the order it wrote it.
#[derive(Default)]
pub(super) struct Page {
    pub(super) tags: Vec<&'static str>,
    pub(super) texts: Vec<String>,
    attributes: Vec<(&'static str, String)>,
}

fn walk(node: &TemplateNode, page: &mut Page) {
    match node {
        TemplateNode::Text { text } => page.texts.push((*text).to_owned()),
        TemplateNode::Element {
            tag,
            attrs,
            children,
            ..
        } => {
            page.tags.push(tag);
            for attr in *attrs {
                if let TemplateAttribute::Static { name, value, .. } = attr {
                    page.attributes.push((name, (*value).to_owned()));
                }
            }
            children.iter().for_each(|child| walk(child, page));
        }
        TemplateNode::Dynamic { .. } => {}
    }
}

impl WriteMutations for Page {
    fn load_template(&mut self, template: Template, index: usize, _: ElementId) {
        if let Some(root) = template.roots.get(index) {
            walk(root, self);
        }
    }

    fn create_text_node(&mut self, value: &str, _: ElementId) {
        self.texts.push(value.to_owned());
    }

    fn set_attribute(
        &mut self,
        name: &'static str,
        _: Option<&'static str>,
        value: &AttributeValue,
        _: ElementId,
    ) {
        if let AttributeValue::Text(value) = value {
            self.attributes.push((name, value.clone()));
        }
    }

    fn append_children(&mut self, _: ElementId, _: usize) {}
    fn assign_node_id(&mut self, _: &'static [u8], _: ElementId) {}
    fn create_placeholder(&mut self, _: ElementId) {}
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

fn app(args: Args) -> Element {
    rsx! {
        Screen {
            sdl: args.sdl,
            outcome: args.outcome,
            fault: args.fault,
            filter: args.filter,
            selected: args.selected,
            on_input: move |_| {},
            on_example: move |()| {},
            on_fault: move |_| {},
            on_filter: move |_| {},
            on_select: move |_| {},
        }
    }
}

pub(super) fn render(args: Args) -> Page {
    let mut page = Page::default();
    VirtualDom::new_with_props(app, args).rebuild(&mut page);
    page
}

impl Page {
    /// Whether a text node says exactly `text`.
    pub(super) fn says(&self, text: &str) -> bool {
        self.texts.iter().any(|shown| shown == text)
    }

    /// What the render set `name` to, in the order it set them.
    pub(super) fn attrs(&self, name: &str) -> Vec<&str> {
        let set = self.attributes.iter().filter(|(set, _)| *set == name);
        set.map(|(_, value)| value.as_str()).collect()
    }

    /// Whether the page names a button, or a field, `label`.
    pub(super) fn names(&self, label: &str) -> bool {
        self.attrs("aria-label").contains(&label)
    }
}
