//! [`SchemaBrowser`], `main`'s `SchemaBrowserLayout` with its `BrowsableItemList`,
//! and [`KindBadge`], `main`'s `KindBadge`: the two-pane browser GraphQL Schema
//! Viewer and Protobuf → JSON show a schema in.

use dioxus::prelude::*;

/// The colour of a [`KindBadge`]: the ones `main`'s two schema browsers use for
/// the kinds of an entry. A look is a named variant here, never a class
/// (ADR-0034 §5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BadgeTone {
    Blue,
    Gray,
    Green,
    Orange,
    Purple,
    Teal,
}

impl BadgeTone {
    fn class(self) -> &'static str {
        match self {
            Self::Blue => "border-blue-700 bg-blue-900/50 text-blue-300",
            Self::Gray => "border-gray-600 bg-gray-800/50 text-gray-400",
            Self::Green => "border-green-700 bg-green-900/50 text-green-300",
            Self::Orange => "border-orange-700 bg-orange-900/50 text-orange-300",
            Self::Purple => "border-purple-700 bg-purple-900/50 text-purple-300",
            Self::Teal => "border-teal-700 bg-teal-900/50 text-teal-300",
        }
    }
}

/// What every colour of badge shares.
const BADGE: &str =
    "inline-flex h-6 w-6 shrink-0 items-center justify-center rounded border text-[10px] font-bold";

/// A small square glyph that says which kind an entry is: `T` for an object,
/// `E` for an enum. `label` is what assistive technology reads, such as
/// "Object type".
#[component]
pub fn KindBadge(glyph: &'static str, label: String, tone: BadgeTone) -> Element {
    rsx! {
        span { class: format!("{BADGE} {}", tone.class()), "aria-label": label, "{glyph}" }
    }
}

/// An entry of the list: what the Tool shows of one type or message.
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    /// The kind badge, which the Tool words in its own vocabulary.
    pub badge: Badge,
    /// What the entry is selected by.
    pub id: String,
    /// The text of the entry.
    pub name: String,
    /// What names the entry's button, such as "User - Object type".
    pub label: String,
}

/// The glyph, the name and the colour of an entry's kind.
#[derive(Clone, Debug, PartialEq)]
pub struct Badge {
    pub glyph: &'static str,
    pub label: String,
    pub tone: BadgeTone,
}

/// The classes of an entry's button. `data-state` is what tells the selected one.
const ENTRY: &str = "flex min-h-[44px] cursor-pointer items-center gap-2 rounded px-2 py-1.5 text-left transition-colors focus-visible:ring-2 focus-visible:ring-primary focus-visible:outline-none data-[state=active]:bg-gray-800 data-[state=active]:text-gray-100 data-[state=inactive]:text-gray-400 data-[state=inactive]:hover:bg-gray-900 data-[state=inactive]:hover:text-gray-200";

/// A filter and a list of entries to choose one from, beside the detail of the
/// one chosen. The detail is announced as it changes. Below tablet width the
/// two stack.
///
/// `empty` is what the list says when no entry is left.
///
/// ```no_run
/// # use dioxus::prelude::*;
/// # use ui::components::schema_browser::{Badge, BadgeTone, Entry, SchemaBrowser};
/// fn browser(selected: Option<String>) -> Element {
///     let entries = vec![Entry {
///         badge: Badge { glyph: "T", label: "Object type".to_owned(), tone: BadgeTone::Blue },
///         id: "User".to_owned(),
///         label: "User - Object type".to_owned(),
///         name: "User".to_owned(),
///     }];
///     rsx! {
///         SchemaBrowser {
///             filter: rsx! {},
///             entries,
///             selected,
///             empty: "No types match filter",
///             on_select: move |_| {},
///             detail: rsx! { p { "Select a type" } },
///         }
///     }
/// }
/// ```
#[component]
pub fn SchemaBrowser(
    filter: Element,
    entries: Vec<Entry>,
    selected: Option<String>,
    empty: &'static str,
    on_select: EventHandler<String>,
    detail: Element,
) -> Element {
    rsx! {
        div { class: "flex flex-col gap-4 tablet:flex-row",
            div { class: "flex w-full shrink-0 flex-col gap-2 tablet:w-64",
                {filter}
                div { class: "flex max-h-80 flex-col gap-0.5 overflow-y-auto",
                    if entries.is_empty() {
                        p { class: "px-2 py-4 text-body-xs text-gray-500", "{empty}" }
                    }
                    for entry in entries {
                        Item {
                            key: "{entry.id}",
                            active: selected.as_deref() == Some(entry.id.as_str()),
                            entry,
                            on_select,
                        }
                    }
                }
            }
            div { class: "min-w-0 grow", "aria-live": "polite", {detail} }
        }
    }
}

#[component]
fn Item(entry: Entry, active: bool, on_select: EventHandler<String>) -> Element {
    let Entry {
        badge,
        id,
        name,
        label,
    } = entry;
    rsx! {
        button {
            class: ENTRY,
            r#type: "button",
            "aria-current": active.then_some("true"),
            "aria-label": label,
            "data-state": if active { "active" } else { "inactive" },
            onclick: move |_| on_select.call(id.clone()),
            KindBadge { glyph: badge.glyph, label: badge.label, tone: badge.tone }
            span { class: "truncate text-body-xs", "{name}" }
        }
    }
}

#[cfg(test)]
mod tests;
