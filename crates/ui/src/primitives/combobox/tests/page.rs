//! A palette in a `VirtualDom`, with a stand-in for the browser's dialog and
//! the keys, edits and pointer events it listens for.

use std::any::Any;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::PoisonError;

use dioxus::core::{AttributeValue, ElementId, Event, Mutation};
use dioxus::prelude::*;

use super::search::ITEMS;
use crate::components::code_field::tests::settle;
use crate::primitives::combobox::CommandPalette;
use crate::primitives::stand_in::StandInBrowser;
use crate::test_support::EVENT_CONVERTER;

mod events;

#[derive(Clone, Default)]
struct World {
    open: Rc<Cell<bool>>,
    /// How many of the items, from the end, the owner no longer gives.
    taken: Rc<Cell<usize>>,
    log: Rc<RefCell<Vec<String>>>,
}

fn owner() -> Element {
    let world = use_context::<World>();
    let asked = world.clone();
    rsx! {
        CommandPalette {
            open: world.open.get(),
            items: ITEMS[..ITEMS.len() - world.taken.get()].to_vec(),
            on_pick: move |item| world.log.borrow_mut().push(format!("picked {item}")),
            on_close_request: move |()| asked.log.borrow_mut().push("asked to close".to_owned()),
        }
    }
}

pub(super) struct Page {
    dom: VirtualDom,
    world: World,
    browser: StandInBrowser,
    /// What each element's attributes were last set to.
    attributes: HashMap<(ElementId, &'static str), String>,
    listeners: Vec<(String, ElementId)>,
    texts: Vec<String>,
}

impl Page {
    pub(super) fn open() -> Self {
        let world = World::default();
        let browser = StandInBrowser::default();
        let mut dom = VirtualDom::new(owner)
            .with_root_context(world.clone())
            .with_root_context(browser.clone());
        dom.rebuild_to_vec();
        let mut page = Self {
            dom,
            world,
            browser,
            attributes: HashMap::new(),
            listeners: Vec::new(),
            texts: Vec::new(),
        };
        page.set_open(true);
        page
    }

    /// The owner renders with a new `open`, and the dialog mounts if it must.
    pub(super) fn set_open(&mut self, open: bool) {
        self.world.open.set(open);
        self.dom.mark_dirty(ScopeId::APP);
        self.settle();
        if open {
            self.browser.dialog_mounted(&self.dom);
            self.settle();
        }
    }

    /// The owner renders without the last `count` items.
    pub(super) fn take_away(&mut self, count: usize) {
        self.world.taken.set(count);
        self.dom.mark_dirty(ScopeId::APP);
        self.settle();
    }

    pub(super) fn exit_ends(&mut self) {
        self.browser.exit_ends(&self.dom);
        self.settle();
    }

    fn settle(&mut self) {
        for edit in settle(&mut self.dom) {
            match edit {
                Mutation::SetAttribute {
                    name, value, id, ..
                } => match value {
                    AttributeValue::Text(text) => {
                        self.attributes.insert((id, name), text);
                    }
                    AttributeValue::Bool(on) => {
                        self.attributes.insert((id, name), on.to_string());
                    }
                    _ => {
                        self.attributes.remove(&(id, name));
                    }
                },
                Mutation::NewEventListener { name, id } => self.listeners.push((name, id)),
                Mutation::CreateTextNode { value, .. } => self.texts.push(value),
                _ => {}
            }
        }
    }

    pub(super) fn attribute(&self, element: ElementId, name: &'static str) -> Option<&str> {
        self.attributes.get(&(element, name)).map(String::as_str)
    }

    /// The one element that has the attribute.
    pub(super) fn with(&self, name: &str) -> ElementId {
        self.attributes
            .keys()
            .find(|(_, attribute)| *attribute == name)
            .map_or_else(
                || unreachable!("no element has {name}"),
                |(element, _)| *element,
            )
    }

    /// The search field: the last element to listen for an edit, since each
    /// opening mounts a new one.
    pub(super) fn field(&self) -> ElementId {
        self.listener("input")
    }

    fn listener(&self, name: &str) -> ElementId {
        self.listeners
            .iter()
            .rev()
            .find(|(heard, _)| heard == name)
            .map_or_else(|| unreachable!("nothing listens for {name}"), |(_, id)| *id)
    }

    /// The option's element: the newest with its id.
    pub(super) fn option(&self, dom_id: &str) -> ElementId {
        let rows = self.listeners.iter().rev();
        rows.filter(|(heard, _)| heard == "mouseenter")
            .map(|(_, id)| *id)
            .find(|id| self.attribute(*id, "id") == Some(dom_id))
            .unwrap_or_else(|| unreachable!("no option {dom_id}"))
    }

    pub(super) fn highlighted(&self) -> Option<&str> {
        self.attribute(self.field(), "aria-activedescendant")
    }

    /// The ids of the options the field's list now marks selected.
    pub(super) fn selected(&self) -> Vec<&str> {
        let found = crate::primitives::combobox::search::found(
            &ITEMS,
            self.attribute(self.field(), "value").unwrap_or_default(),
        );
        let ids = found
            .iter()
            .map(|item| format!("command-palette-option-{}", item.id));
        ids.map(|dom_id| self.option(&dom_id))
            .filter(|row| self.attribute(*row, "aria-selected") == Some("true"))
            .filter_map(|row| self.attribute(row, "id"))
            .collect()
    }

    pub(super) fn drew(&self, text: &str) -> bool {
        self.texts.iter().any(|drawn| drawn == text)
    }

    pub(super) fn log(&self) -> Vec<String> {
        self.world.log.borrow().clone()
    }

    /// Whether the palette prevented the key's default.
    pub(super) fn press(&mut self, key: Key) -> bool {
        self.send("keydown", self.field(), events::Sent::Key(key, false))
    }

    pub(super) fn repeat(&mut self, key: Key) -> bool {
        self.send("keydown", self.field(), events::Sent::Key(key, true))
    }

    pub(super) fn type_in(&mut self, text: &str) {
        self.send("input", self.field(), events::Sent::Text(text.to_owned()));
    }

    /// An edit and then a key, with no redraw between: a browser can hand over
    /// both before the next frame.
    pub(super) fn type_and_press(&mut self, text: &str, key: Key) {
        let field = self.field();
        self.deliver("input", field, events::Sent::Text(text.to_owned()));
        self.send("keydown", field, events::Sent::Key(key, false));
    }

    /// Two keys with no redraw between.
    pub(super) fn press_both(&mut self, first: Key, then: Key) {
        let field = self.field();
        self.deliver("keydown", field, events::Sent::Key(first, false));
        self.send("keydown", field, events::Sent::Key(then, false));
    }

    /// A key and then a click, with no redraw between.
    pub(super) fn press_and_click(&mut self, key: Key, dom_id: &str) {
        let row = self.option(dom_id);
        self.deliver("keydown", self.field(), events::Sent::Key(key, false));
        self.send("click", row, events::Sent::Mouse);
    }

    pub(super) fn hover(&mut self, dom_id: &str) {
        self.send("mouseenter", self.option(dom_id), events::Sent::Mouse);
    }

    pub(super) fn click(&mut self, dom_id: &str) {
        self.send("click", self.option(dom_id), events::Sent::Mouse);
    }

    fn send(&mut self, name: &str, element: ElementId, sent: events::Sent) -> bool {
        let prevented = self.deliver(name, element, sent);
        self.settle();
        prevented
    }

    /// Hands the event over and does not redraw.
    fn deliver(&self, name: &str, element: ElementId, sent: events::Sent) -> bool {
        let sending = EVENT_CONVERTER
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        dioxus::html::set_event_converter(Box::new(events::Converter(sent)));
        let data: Rc<dyn Any> = Rc::new(dioxus::html::PlatformEventData::new(Box::new(())));
        let event = Event::new(data, true);
        self.dom
            .runtime()
            .handle_event(name, event.clone(), element);
        drop(sending);
        !event.default_action_enabled()
    }
}
