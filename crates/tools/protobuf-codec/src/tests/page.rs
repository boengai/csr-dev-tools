//! What a render of the whole Tool for a state puts on the page: the text,
//! the attributes and the tags of its templates, with what it sets besides.

use dioxus::core::{
    AttributeValue, ElementId, Template, TemplateAttribute, TemplateNode, WriteMutations,
};

use super::*;
use crate::codec::Action;
use crate::view::Screen;

/// The state a render is made for.
#[derive(Clone, PartialEq)]
pub(super) struct Args {
    pub(super) action: Action,
    pub(super) names: Vec<String>,
    pub(super) error: Option<String>,
    pub(super) result: Option<String>,
    pub(super) current: bool,
    pub(super) format: String,
}

impl Args {
    pub(super) fn new(action: Action) -> Self {
        Self {
            action,
            names: Vec::new(),
            error: None,
            result: None,
            current: true,
            format: "base64".to_owned(),
        }
    }

    pub(super) fn with_types(mut self, names: &[&str]) -> Self {
        self.names = names.iter().map(|name| (*name).to_owned()).collect();
        self
    }
}

/// What a render wrote, in the order it wrote it.
#[derive(Default)]
pub(super) struct Page {
    pub(super) texts: Vec<String>,
    attributes: Vec<(&'static str, String)>,
}

fn walk(node: &TemplateNode, page: &mut Page) {
    match node {
        TemplateNode::Text { text } => page.texts.push((*text).to_owned()),
        TemplateNode::Element {
            attrs, children, ..
        } => {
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
        match value {
            AttributeValue::Text(value) => self.attributes.push((name, value.clone())),
            AttributeValue::Bool(value) => self.attributes.push((name, value.to_string())),
            _ => {}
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
    let message_type = args.names.first().cloned().unwrap_or_default();
    rsx! {
        Screen {
            action: args.action,
            schema: "",
            source: "",
            format: args.format,
            names: args.names,
            message_type,
            error: args.error,
            result: args.result,
            current: args.current,
            on_schema: move |_| {},
            on_source: move |_| {},
            on_format: move |_| {},
            on_type: move |_| {},
            on_files: move |_| {},
            on_download: move |()| {},
            on_fault: move |_| {},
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
