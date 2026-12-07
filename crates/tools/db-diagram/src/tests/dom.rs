//! What a render wrote, and the events sent back to it.

use std::any::Any;
use std::future::Future;
use std::pin::pin;
use std::rc::Rc;
use std::sync::{Mutex, PoisonError};
use std::task::{Context, Poll, Waker};

use dioxus::core::{
    AttributeValue, ElementId, Event, Template, TemplateAttribute, TemplateNode, WriteMutations,
};
use dioxus::prelude::*;
use logic_diagram::{DiagramCodecs, DiagramEditor, EditorParts, MemoryStorage, SequentialMinters};

mod events;

/// An editor that saves in memory, with ids counted from one.
pub(super) fn editor(storage: &Rc<MemoryStorage>) -> DiagramEditor {
    DiagramEditor::new(EditorParts {
        storage: Box::new(Rc::clone(storage)),
        codecs: Box::new(DiagramCodecs),
        minters: Box::new(SequentialMinters::default()),
        clock: Box::new(|| "2026-01-01T00:00:00.000Z".to_owned()),
    })
}

/// Everything the renders so far have written. A change adds to it, so the last
/// value of an element's attribute is the one it has.
#[derive(Default)]
pub(super) struct Written {
    pub(super) texts: Vec<String>,
    /// The attributes the templates hold.
    fixed: Vec<(&'static str, &'static str)>,
    set: Vec<(ElementId, &'static str, String)>,
    listeners: Vec<(&'static str, ElementId)>,
}

impl Written {
    fn walk(&mut self, node: &TemplateNode) {
        match node {
            TemplateNode::Text { text } => self.texts.push((*text).to_owned()),
            TemplateNode::Element {
                attrs, children, ..
            } => {
                for attr in *attrs {
                    if let TemplateAttribute::Static { name, value, .. } = attr {
                        self.fixed.push((name, value));
                    }
                }
                children.iter().for_each(|child| self.walk(child));
            }
            TemplateNode::Dynamic { .. } => {}
        }
    }

    pub(super) fn says(&self, text: &str) -> bool {
        self.texts.contains(&text.to_owned())
    }

    /// Whether any element has `value` in `name`.
    pub(super) fn has(&self, name: &str, value: &str) -> bool {
        self.fixed.contains(&(name, value)) || !self.with(name, value).is_empty()
    }

    /// The elements whose `name` was set to `value`, in the order drawn.
    pub(super) fn with(&self, name: &str, value: &str) -> Vec<ElementId> {
        self.set
            .iter()
            .filter(|(_, each, held)| *each == name && held == value)
            .map(|(id, ..)| *id)
            .collect()
    }

    pub(super) fn attribute(&self, id: ElementId, name: &str) -> Option<&str> {
        self.set
            .iter()
            .rev()
            .find(|(each, held, _)| *each == id && *held == name)
            .map(|(.., value)| value.as_str())
    }

    /// Whether a `class` that was set holds the word `class`.
    pub(super) fn has_class(&self, class: &str) -> bool {
        self.set
            .iter()
            .filter(|(_, name, _)| *name == "class")
            .any(|(.., value)| value.split(' ').any(|each| each == class))
    }

    pub(super) fn listeners(&self, event: &str) -> Vec<ElementId> {
        self.listeners
            .iter()
            .filter(|(each, _)| *each == event)
            .map(|(_, id)| *id)
            .collect()
    }
}

impl WriteMutations for Written {
    fn load_template(&mut self, template: Template, index: usize, _: ElementId) {
        if let Some(root) = template.roots.get(index) {
            self.walk(root);
        }
    }

    fn create_text_node(&mut self, value: &str, _: ElementId) {
        self.texts.push(value.to_owned());
    }

    fn set_node_text(&mut self, value: &str, _: ElementId) {
        self.texts.push(value.to_owned());
    }

    fn set_attribute(
        &mut self,
        name: &'static str,
        _: Option<&'static str>,
        value: &AttributeValue,
        id: ElementId,
    ) {
        let value = match value {
            AttributeValue::Text(value) => value.clone(),
            AttributeValue::Bool(value) => value.to_string(),
            AttributeValue::Int(value) => value.to_string(),
            AttributeValue::Float(value) => value.to_string(),
            _ => return,
        };
        self.set.push((id, name, value));
    }

    fn create_event_listener(&mut self, name: &'static str, id: ElementId) {
        self.listeners.push((name, id));
    }

    fn append_children(&mut self, _: ElementId, _: usize) {}
    fn assign_node_id(&mut self, _: &'static [u8], _: ElementId) {}
    fn create_placeholder(&mut self, _: ElementId) {}
    fn replace_node_with(&mut self, _: ElementId, _: usize) {}
    fn replace_placeholder_with_nodes(&mut self, _: &'static [u8], _: usize) {}
    fn insert_nodes_after(&mut self, _: ElementId, _: usize) {}
    fn insert_nodes_before(&mut self, _: ElementId, _: usize) {}
    fn remove_event_listener(&mut self, _: &'static str, _: ElementId) {}
    fn remove_node(&mut self, _: ElementId) {}
    fn push_root(&mut self, _: ElementId) {}
}

/// A component drawn, with what it has written.
pub(super) struct Drawn {
    pub(super) vdom: VirtualDom,
    pub(super) page: Written,
}

impl Drawn {
    pub(super) fn new(app: fn() -> Element) -> Self {
        let mut vdom = VirtualDom::new(app);
        let mut page = Written::default();
        vdom.rebuild(&mut page);
        let mut drawn = Self { vdom, page };
        drawn.settle();
        drawn
    }

    /// Runs the effects and draws what they changed.
    pub(super) fn settle(&mut self) {
        let mut context = Context::from_waker(Waker::noop());
        for _ in 0..4 {
            self.vdom.render_immediate(&mut self.page);
            // Pending when it has nothing left to do, which is as good as ready.
            match pin!(self.vdom.wait_for_work()).poll(&mut context) {
                Poll::Ready(()) | Poll::Pending => {}
            }
        }
    }

    pub(super) fn click(&mut self, id: ElementId) {
        self.send("click", id);
    }

    pub(super) fn input(&mut self, id: ElementId, value: &str) {
        events::type_next(value);
        self.send("input", id);
    }

    fn send(&mut self, event: &str, id: ElementId) {
        // The converter is the process's, and tests run on several threads.
        static CONVERTER: Mutex<()> = Mutex::new(());
        let _sending = CONVERTER.lock().unwrap_or_else(PoisonError::into_inner);
        events::install();
        let data: Rc<dyn Any> = Rc::new(dioxus::html::PlatformEventData::new(Box::new(())));
        self.vdom
            .runtime()
            .handle_event(event, Event::new(data, true), id);
        self.settle();
    }
}
