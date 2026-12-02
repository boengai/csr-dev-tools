use dioxus::core::{
    AttributeValue, ElementId, Mutation, Template, TemplateAttribute, TemplateNode,
};

use super::*;
use crate::test_support::{attributes, text};

fn cell() -> Element {
    rsx! {
        CssOutputCell {
            copy_label: "CSS box-shadow",
            value: "box-shadow: 4px 4px 8px 0px rgba(0, 0, 0, 0.25);",
        }
    }
}

/// The text a render creates, in order. Fixed text is in a template, not here.
fn texts(app: fn() -> Element) -> Vec<String> {
    let mut page = VirtualDom::new(app);
    let mut shown = Vec::new();
    for edit in page.rebuild_to_vec().edits {
        if let Mutation::CreateTextNode { value, .. } = edit {
            shown.push(value);
        }
    }
    shown
}

/// The fixed text and attributes a render's templates hold: in no edit.
#[derive(Default)]
struct Fixed {
    texts: Vec<&'static str>,
    attrs: Vec<(&'static str, &'static str)>,
}

fn walk(node: &TemplateNode, fixed: &mut Fixed) {
    match node {
        TemplateNode::Text { text } => fixed.texts.push(text),
        TemplateNode::Element {
            attrs, children, ..
        } => {
            for attr in *attrs {
                if let TemplateAttribute::Static { name, value, .. } = attr {
                    fixed.attrs.push((name, value));
                }
            }
            for child in *children {
                walk(child, fixed);
            }
        }
        TemplateNode::Dynamic { .. } => {}
    }
}

impl dioxus::core::WriteMutations for Fixed {
    fn load_template(&mut self, template: Template, _: usize, _: ElementId) {
        for root in template.roots {
            walk(root, self);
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
    fn set_attribute(
        &mut self,
        _: &'static str,
        _: Option<&'static str>,
        _: &AttributeValue,
        _: ElementId,
    ) {
    }
    fn set_node_text(&mut self, _: &str, _: ElementId) {}
    fn create_event_listener(&mut self, _: &'static str, _: ElementId) {}
    fn remove_event_listener(&mut self, _: &'static str, _: ElementId) {}
    fn remove_node(&mut self, _: ElementId) {}
    fn push_root(&mut self, _: ElementId) {}
}

fn fixed(app: fn() -> Element) -> Fixed {
    let mut fixed = Fixed::default();
    VirtualDom::new(app).rebuild(&mut fixed);
    fixed
}

#[test]
fn it_is_a_label_and_the_css_in_a_pre() {
    let fixed = fixed(cell);
    assert!(fixed.texts.contains(&"CSS Output"));
    assert_eq!(
        texts(cell).last().map(String::as_str),
        Some("box-shadow: 4px 4px 8px 0px rgba(0, 0, 0, 0.25);")
    );
}

#[test]
fn a_change_is_announced_politely() {
    assert!(fixed(cell).attrs.contains(&("aria-live", "polite")));
}

#[test]
fn the_copy_button_is_named_for_what_it_copies() {
    assert_eq!(
        attributes(cell).get("aria-label"),
        Some(&text("Copy CSS box-shadow to clipboard"))
    );
}

#[test]
fn css_that_looks_like_markup_is_text() {
    fn app() -> Element {
        rsx! {
            CssOutputCell { copy_label: "CSS", value: "<img src=x onerror=alert(1)>" }
        }
    }
    assert_eq!(
        texts(app).last().map(String::as_str),
        Some("<img src=x onerror=alert(1)>")
    );
    assert!(!attributes(app).contains_key("src"));
}
