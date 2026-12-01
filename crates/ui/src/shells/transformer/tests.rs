//! What the shell draws for each source kind.

use dioxus::core::{ElementId, Template, TemplateNode, WriteMutations};

use super::*;

/// The element tags `app` renders, as its template holds them. The edits
/// alone name no tag: an element is cloned out of its template.
#[derive(Default)]
struct Tags(Vec<&'static str>);

impl WriteMutations for Tags {
    fn load_template(&mut self, template: Template, _: usize, _: ElementId) {
        fn walk(node: &TemplateNode, tags: &mut Vec<&'static str>) {
            if let TemplateNode::Element { tag, children, .. } = node {
                tags.push(tag);
                for child in *children {
                    walk(child, tags);
                }
            }
        }
        for root in template.roots {
            walk(root, &mut self.0);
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
        _: &dioxus::core::AttributeValue,
        _: ElementId,
    ) {
    }
    fn set_node_text(&mut self, _: &str, _: ElementId) {}
    fn create_event_listener(&mut self, _: &'static str, _: ElementId) {}
    fn remove_event_listener(&mut self, _: &'static str, _: ElementId) {}
    fn remove_node(&mut self, _: ElementId) {}
    fn push_root(&mut self, _: ElementId) {}
}

fn tags(app: fn() -> Element) -> Vec<&'static str> {
    let mut mutations = Tags::default();
    VirtualDom::new(app).rebuild(&mut mutations);
    mutations.0
}

fn draw(source: Source) -> Element {
    source(
        "Source".to_owned(),
        "Type here...".to_owned(),
        String::new(),
        EventHandler::new(|_| {}),
    )
}

#[test]
fn the_text_source_is_a_one_line_input() {
    assert_eq!(
        tags(|| draw(text_source)),
        ["fieldset", "label", "div", "input"]
    );
}

#[test]
fn the_textarea_source_is_a_textarea() {
    assert_eq!(
        tags(|| draw(textarea_source)),
        ["fieldset", "label", "div", "textarea"]
    );
}
