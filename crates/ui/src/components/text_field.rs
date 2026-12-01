//! [`TextField`], `main`'s `FieldForm` with a `text` or `textarea` input: a
//! field under its label.

use std::sync::atomic::{AtomicU32, Ordering};

use dioxus::prelude::*;

/// What tells the fields' ids apart, as React's `useId` does.
static NEXT_ID: AtomicU32 = AtomicU32::new(0);

/// Which control a field draws, `main`'s `FieldForm` `type`: a one-line
/// `text` input, or a `textarea` that fills the source pane.
#[derive(Clone, Copy, Default, PartialEq)]
pub(crate) enum FieldKind {
    #[default]
    Text,
    Textarea,
}

#[component]
pub(crate) fn TextField(
    label: String,
    /// The input's `name`, which the specs find it by.
    name: &'static str,
    placeholder: String,
    value: String,
    on_input: EventHandler<String>,
    #[props(default)] kind: FieldKind,
) -> Element {
    let id = use_hook(|| format!("field-{}", NEXT_ID.fetch_add(1, Ordering::Relaxed)));
    // `main`'s `TextAreaInput` takes the pane's height, from four rows up to `90dvh`, and scrolls
    // past it, as `main` does: `h-auto` and no `items-center`.
    let (fields, wrapper) = match kind {
        FieldKind::Text => (
            "flex w-full flex-col gap-1",
            "flex w-full grow cursor-pointer items-center justify-between gap-2 rounded-sm border border-gray-700 bg-gray-950 px-4 py-2 text-gray-200 transition-colors focus-within:border-primary focus-within:shadow-[0_0_0_2px_oklch(0.55_0.22_310/0.15)]",
        ),
        FieldKind::Textarea => (
            "flex min-h-0 w-full grow flex-col gap-1",
            "flex h-auto max-h-[90dvh] min-h-0 w-full grow cursor-pointer flex-col gap-2 rounded-sm border border-gray-700 bg-gray-950 px-4 py-2 text-gray-200 transition-colors focus-within:border-primary focus-within:shadow-[0_0_0_2px_oklch(0.55_0.22_310/0.15)]",
        ),
    };
    rsx! {
        fieldset { class: "{fields}",
            label {
                class: "flex min-h-8 shrink-0 items-center pl-2 text-gray-100",
                r#for: "{id}",
                id: "{id}-label",
                "{label}"
            }
            div { class: "{wrapper}",
                match kind {
                    FieldKind::Text => rsx! {
                        input {
                            class: "w-full grow",
                            id: "{id}",
                            name,
                            r#type: "text",
                            autocomplete: "off",
                            autocorrect: "off",
                            spellcheck: "false",
                            placeholder,
                            value,
                            oninput: move |event| on_input.call(event.value()),
                        }
                    },
                    FieldKind::Textarea => rsx! {
                        textarea {
                            class: "w-full grow resize-none",
                            id: "{id}",
                            name,
                            rows: 4,
                            autocomplete: "off",
                            autocorrect: "off",
                            spellcheck: "false",
                            placeholder,
                            value,
                            oninput: move |event| on_input.call(event.value()),
                        }
                    },
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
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

    #[test]
    fn a_text_field_is_a_one_line_input() {
        fn app() -> Element {
            rsx! {
                TextField {
                    label: "URL",
                    name: "dialog-source",
                    placeholder: "https://example.com",
                    value: "",
                    on_input: move |_| {},
                }
            }
        }
        assert_eq!(tags(app), ["fieldset", "label", "div", "input"]);
    }

    #[test]
    fn a_textarea_field_is_a_textarea() {
        fn app() -> Element {
            rsx! {
                TextField {
                    kind: FieldKind::Textarea,
                    label: "Source",
                    name: "dialog-source",
                    placeholder: "Type here...",
                    value: "",
                    on_input: move |_| {},
                }
            }
        }
        assert_eq!(tags(app), ["fieldset", "label", "div", "textarea"]);
    }
}
