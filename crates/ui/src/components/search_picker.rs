//! [`SearchPicker`], `main`'s `TimezoneSearchPicker` in
//! `TimezoneConverter.tsx`: a one-line field that searches a long list and
//! picks one item from it. The field is the combobox (ARIA 1.2) and keeps
//! focus; the list under it is a `listbox` of `option`s, opened by typing,
//! moved with the arrow keys, picked with Enter or a click, and closed with
//! Escape or by leaving the field.

use std::rc::Rc;
use std::sync::atomic::Ordering;

use dioxus::logger::tracing::warn;
use dioxus::prelude::*;
use platform::ElementRef;
use platform::scroll::into_view_nearest;

use super::text_field::NEXT_ID;

/// At most this many items show, however many match.
const LIMIT: usize = 50;

/// One item of the list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PickerItem {
    /// What the owner is handed when the item is picked.
    pub id: String,
    /// Shown first, in the strong colour.
    pub name: String,
    /// Shown after the name, muted.
    pub detail: String,
    /// Shown with a star after the detail.
    pub marked: bool,
    /// What a search looks at: the item is found when each word of the query
    /// is part of one of them.
    pub tokens: Vec<String>,
}

/// The items of a picker, in the order the list shows them. Two sets are the
/// same when they are the same allocation, so a render does not compare a
/// long list item by item.
#[derive(Clone)]
pub struct PickerItems(Rc<[PickerItem]>);

impl PickerItems {
    pub fn new(items: Vec<PickerItem>) -> Self {
        Self(items.into())
    }

    /// The items, in order.
    pub fn picker_items(&self) -> &[PickerItem] {
        &self.0
    }
}

impl PartialEq for PickerItems {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

/// Says whether a query finds an item with the tokens it is given. A blank
/// query must find every item.
#[derive(Clone, Copy)]
pub struct Matches(pub fn(&str, &[String]) -> bool);

impl PartialEq for Matches {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::fn_addr_eq(self.0, other.0)
    }
}

/// The items a query shows, as positions in `items`: those `matches` says the
/// query finds, the first [`LIMIT`] of them. A blank query finds every item
/// `matches` does.
fn visible(items: &[PickerItem], query: &str, matches: Matches) -> Vec<usize> {
    let found = items
        .iter()
        .enumerate()
        .filter(|(_, item)| (matches.0)(query, &item.tokens));
    found.map(|(index, _)| index).take(LIMIT).collect()
}

/// Where the highlight goes for an arrow key: down from nothing is the first
/// row, up from nothing is nothing, and neither wraps round the ends.
fn step(active: Option<usize>, down: bool, len: usize) -> Option<usize> {
    match (active, down) {
        _ if len == 0 => None,
        (None, true) => Some(0),
        (Some(at), true) => Some((at + 1).min(len - 1)),
        (Some(at), false) => Some(at.saturating_sub(1)),
        (None, false) => None,
    }
}

/// The ids of the elements rows were drawn as, by item, to scroll to.
type Rows = Signal<Vec<(String, ElementRef)>>;

/// A field that searches `items` and picks one.
///
/// `matches` says whether the query as typed finds an item. `on_select` is called with the
/// picked item's `id`, and the field is cleared and the list closed.
///
/// It takes an `id` for a `<label for>` to name it, or an `aria_label` when no
/// label does. It takes no class (ADR-0034 §5).
#[component]
pub fn SearchPicker(
    id: Option<&'static str>,
    aria_label: Option<&'static str>,
    /// The input's `name`, which the specs find it by.
    name: &'static str,
    placeholder: &'static str,
    /// What the list says when nothing matches.
    empty: &'static str,
    items: PickerItems,
    matches: Matches,
    on_select: EventHandler<String>,
) -> Element {
    let list_id = use_hook(|| format!("search-picker-{}", NEXT_ID.fetch_add(1, Ordering::Relaxed)));
    let mut query = use_signal(String::new);
    let mut open = use_signal(|| false);
    let mut active = use_signal(|| None::<usize>);
    let rows: Rows = use_signal(Vec::new);
    let shown = visible(&items.0, &query.read(), matches);
    let close = use_callback(move |()| {
        open.set(false);
        active.set(None);
    });
    let pick = use_callback(move |picked: String| {
        on_select.call(picked);
        query.set(String::new());
        close.call(());
    });
    let ids: Vec<String> = shown.iter().map(|&at| items.0[at].id.clone()).collect();
    let active_id = active()
        .and_then(|at| ids.get(at))
        .map(|id| format!("{list_id}-{id}"));
    rsx! {
        div { class: "relative", onfocusout: move |_| close.call(()),
            div { class: "flex w-full grow cursor-pointer items-center justify-between gap-2 rounded-sm border border-gray-700 bg-gray-950 px-4 py-2 text-gray-200 transition-colors focus-within:border-primary focus-within:shadow-[0_0_0_2px_oklch(0.55_0.22_310/0.15)]",
                input {
                    class: "w-full grow",
                    id,
                    name,
                    r#type: "text",
                    role: "combobox",
                    autocomplete: "off",
                    autocorrect: "off",
                    spellcheck: "false",
                    placeholder,
                    value: "{query}",
                    "aria-activedescendant": active_id,
                    "aria-autocomplete": "list",
                    "aria-controls": "{list_id}",
                    "aria-expanded": "{open}",
                    "aria-label": aria_label,
                    oninput: move |event| {
                        query.set(event.value());
                        open.set(true);
                        active.set(None);
                    },
                    onkeydown: {
                        let ids = ids.clone();
                        move |event| {
                            let keyed = on_key(&event.key(), open(), active(), &ids);
                            apply(keyed, &event, &ids, rows, (active, close, pick));
                        }
                    },
                }
            }
            if open() {
                ul {
                    class: "absolute z-10 mt-1 max-h-48 w-full overflow-y-auto rounded-md border border-gray-700 bg-gray-900 shadow-lg",
                    id: "{list_id}",
                    role: "listbox",
                    // The field keeps focus: a press on the list must not take it.
                    onmousedown: move |event| event.prevent_default(),
                    if shown.is_empty() {
                        li { class: "px-3 py-2 text-body-xs text-gray-500", "{empty}" }
                    }
                    for (at, item) in shown.iter().map(|&at| &items.0[at]).enumerate() {
                        {option(item, format!("{list_id}-{}", item.id), active() == Some(at), pick, rows)}
                    }
                }
            }
        }
    }
}

/// What a key does to an open list.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Keyed {
    Nothing,
    Close,
    Move(Option<usize>),
    Pick(String),
}

/// What `key` does to a picker that is `open`, has `active` highlighted and
/// shows the items `ids`. A closed list answers no key.
fn on_key(key: &Key, open: bool, active: Option<usize>, ids: &[String]) -> Keyed {
    if !open {
        return Keyed::Nothing;
    }
    match key {
        Key::Escape => Keyed::Close,
        Key::ArrowDown => Keyed::Move(step(active, true, ids.len())),
        Key::ArrowUp => Keyed::Move(step(active, false, ids.len())),
        Key::Enter => active
            .and_then(|at| ids.get(at))
            .map_or(Keyed::Nothing, |id| Keyed::Pick(id.clone())),
        _ => Keyed::Nothing,
    }
}

/// Does what [`on_key`] says, and keeps the browser from also acting on a key
/// the picker took.
fn apply(
    keyed: Keyed,
    event: &KeyboardEvent,
    ids: &[String],
    rows: Rows,
    (mut active, close, pick): (Signal<Option<usize>>, Callback<()>, Callback<String>),
) {
    if keyed != Keyed::Nothing {
        event.prevent_default();
    }
    match keyed {
        Keyed::Nothing => {}
        Keyed::Close => close.call(()),
        Keyed::Pick(id) => pick.call(id),
        Keyed::Move(at) => {
            active.set(at);
            let row = at
                .and_then(|at| ids.get(at))
                .and_then(|id| row_of(&rows.peek(), id));
            if let Some(Err(error)) = row.as_ref().map(into_view_nearest) {
                warn!("the picker's row cannot be scrolled to: {error}");
            }
        }
    }
}

/// The element the row of `id` was drawn as.
fn row_of(rows: &[(String, ElementRef)], id: &str) -> Option<ElementRef> {
    rows.iter()
        .find(|(row, _)| row == id)
        .map(|(_, element)| element.clone())
}

/// One row of the list.
fn option(
    item: &PickerItem,
    dom_id: String,
    selected: bool,
    pick: Callback<String>,
    mut rows: Rows,
) -> Element {
    let colour = if selected { "bg-gray-800" } else { "" };
    let (picked, mounted) = (item.id.clone(), item.id.clone());
    rsx! {
        li {
            key: "{item.id}",
            id: dom_id,
            role: "option",
            class: "cursor-pointer px-3 py-2 text-body-sm text-gray-300 hover:bg-gray-800 {colour}",
            "aria-selected": "{selected}",
            onclick: move |_| pick.call(picked.clone()),
            onmounted: move |event| {
                if let Ok(row) = ElementRef::from_mounted(&event) {
                    let mut rows = rows.write();
                    rows.retain(|(id, _)| *id != mounted);
                    rows.push((mounted.clone(), row));
                }
            },
            span { class: "font-medium text-gray-100", "{item.name}" }
            span { class: "ml-1 text-gray-500", "{item.detail}" }
            if item.marked {
                span { class: "ml-1", "★" }
            }
        }
    }
}

#[cfg(test)]
mod tests;
