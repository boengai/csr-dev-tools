//! What the shell draws for each source kind.

use dioxus::core::{ElementId, Mutation, Template, TemplateNode, WriteMutations};

use super::*;
use crate::components::code_field::tests::settle;
use crate::frame::presentation::ToolPresentation;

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

/// Drawn inside a component, as the shell draws it: it holds a `Transform`.
fn draw(source: Source) -> Element {
    let transform = use_transform(|_| Ok(Vec::new()));
    source(
        "Source".to_owned(),
        "Type here...".to_owned(),
        String::new(),
        EventHandler::new(|_| {}),
        &transform,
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

/// A label finds its field by id: two kinds in one page must not share one.
#[test]
fn a_text_and_a_textarea_source_have_their_own_ids() {
    let ids: Vec<String> = VirtualDom::new(|| {
        rsx! {
            {draw(text_source)}
            {draw(textarea_source)}
        }
    })
    .rebuild_to_vec()
    .edits
    .into_iter()
    .filter_map(|edit| match edit {
        dioxus::core::Mutation::SetAttribute {
            name: "id",
            value: dioxus::core::AttributeValue::Text(id),
            ..
        } => Some(id),
        _ => None,
    })
    .collect();
    assert_eq!(ids.len(), 4, "a field and its label, twice: {ids:?}");
    let mut distinct = ids.clone();
    distinct.sort();
    distinct.dedup();
    assert_eq!(distinct, {
        let mut sorted = ids;
        sorted.sort();
        sorted
    });
}

#[test]
fn the_code_source_is_a_field_with_an_editor_to_draw_in() {
    assert_eq!(
        tags(|| draw(code_source)),
        ["fieldset", "label", "div", "div"]
    );
}

fn code_tool() -> TransformerShellProps {
    TransformerShellProps {
        title: "JSON Formatter".to_owned(),
        description: None,
        trigger_label: "Format",
        source_label: "JSON".to_owned(),
        source_placeholder: "{}".to_owned(),
        result_label: "Formatted".to_owned(),
        result_placeholder: "Paste JSON to format it".to_owned(),
        compute: |source| Ok(vec![Field::new("Source", source)]),
    }
}

/// A bridge that did not load is no input error, but it is why the Tool has
/// no source to type in, so the status slot says so, and no toast does.
#[test]
fn a_code_source_whose_bridge_does_not_load_says_so_in_the_status_slot() {
    let mut vdom = VirtualDom::new(|| {
        let register_reset = use_callback(|_: Option<EventHandler<()>>| {});
        use_context_provider(|| ToolPresentation::Page { register_reset });
        ToolView::transformer_code(code_tool()).into_element()
    });
    let mut edits = vdom.rebuild_to_vec().edits;
    edits.extend(settle(&mut vdom));
    assert!(
        edits.iter().any(|edit| matches!(
            edit,
            Mutation::CreateTextNode { value, .. } | Mutation::SetText { value, .. }
                if value == "no browser to load a bridge in"
        )),
        "{edits:?}"
    );
}
