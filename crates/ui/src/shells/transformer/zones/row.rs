//! What the zones row draws: the source zone's picker and the Now button, the
//! chips of the targets and the picker that adds one.

use dioxus::prelude::*;

use super::favorites::{Favorites, toggled};
use super::{Chosen, List, Zone, Zones};
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::search_picker::{PickerItem, PickerItems, SearchPicker};
use crate::shells::transformer::run::Transform;

/// The id the source zone's label names its field by: one Tool is open at a
/// time.
const SOURCE_ID: &str = "source-timezone-search";

/// What the row's controls do: choose a source and targets, star a zone, and
/// open or close the picker that adds a target.
#[derive(Clone, Copy)]
struct Handles {
    choose: Callback<(String, Vec<String>)>,
    star: Callback<String>,
    adding: Signal<bool>,
}

#[component]
pub(super) fn ZonesRowView(transform: Transform, zones: Zones) -> Element {
    let list: List = use_hook(|| (zones.list)().into());
    let (favorites, stars) = use_hook(|| Favorites::open(zones.favorites.as_str()));
    let mut starred = use_signal(|| stars);
    let adding = use_signal(|| false);
    let items = use_memo({
        let list = list.clone();
        move || items(&list, &starred.read())
    });
    let chosen = transform.choice();
    let chosen = Chosen::of(&chosen);
    let (source, targets) = (
        chosen.source().to_owned(),
        chosen.targets().map(str::to_owned).collect::<Vec<_>>(),
    );
    let handles = Handles {
        choose: use_callback(move |(source, targets): (String, Vec<String>)| {
            let mut transform = transform;
            transform.choose(Chosen::encode(&source, &targets));
        }),
        star: use_callback(move |id: String| {
            let next = toggled(&starred.peek(), &id);
            favorites.save(&next);
            starred.set(next);
        }),
        adding,
    };
    let summary = list
        .iter()
        .find(|zone| zone.id == source)
        .map(|zone| zone.summary.clone());
    rsx! {
        div { class: "flex w-full flex-col gap-3",
            div { class: "flex flex-wrap items-end gap-4",
                div { class: "flex w-full flex-col gap-1 tablet:w-72",
                    label { class: "text-body-xs text-gray-500", r#for: SOURCE_ID,
                        "{zones.source_label}"
                        if let Some(summary) = summary {
                            span { class: "ml-2 rounded bg-gray-800 px-2 py-0.5 text-gray-200",
                                "{summary}"
                            }
                        }
                    }
                    SearchPicker {
                        id: SOURCE_ID,
                        name: "timezone-search",
                        placeholder: zones.source_placeholder,
                        empty: zones.empty,
                        items: items(),
                        matches: zones.matches,
                        on_select: {
                            let targets = targets.clone();
                            move |id: String| handles.choose.call((id, targets.clone()))
                        },
                    }
                }
                {now_button(&zones, transform)}
            }
            {
                targets_block(
                    &zones,
                    &list,
                    &items(),
                    (&source, &targets),
                    &starred.read(),
                    handles,
                )
            }
        }
    }
}

/// The Now button: sets the source and runs the Tool at once. A clock that
/// gives none leaves the source as it is.
fn now_button(zones: &Zones, transform: Transform) -> Element {
    let (zones, label) = (*zones, zones.now_label);
    rsx! {
        Button {
            test_id: "now-button",
            size: ButtonSize::Small,
            variant: ButtonVariant::Primary,
            on_click: move |()| {
                let mut transform = transform;
                if let Some(text) = zones.now_for(&transform.choice()) {
                    transform.replace(text);
                }
            },
            "{label}"
        }
    }
}

/// The picker's items: the starred zones first, in the order of the list, then
/// the rest.
pub(super) fn items(list: &[Zone], starred: &[String]) -> PickerItems {
    let is_starred = |zone: &Zone| starred.contains(&zone.id);
    let item = |zone: &Zone| PickerItem {
        id: zone.id.clone(),
        name: zone.city.clone(),
        detail: zone.detail.clone(),
        marked: is_starred(zone),
        tokens: zone.tokens.clone(),
    };
    let (stars, rest): (Vec<_>, Vec<_>) = list.iter().partition(|zone| is_starred(zone));
    PickerItems::new(stars.into_iter().chain(rest).map(item).collect())
}

/// The targets as chips, and the button and the picker that add one.
fn targets_block(
    zones: &Zones,
    list: &[Zone],
    items: &PickerItems,
    (source, targets): (&str, &[String]),
    starred: &[String],
    handles: Handles,
) -> Element {
    let adding = handles.adding;
    let source = source.to_owned();
    let add = {
        let (source, targets) = (source.clone(), targets.to_vec());
        move |id: String| {
            let mut adding = adding;
            adding.set(false);
            if !targets.contains(&id) {
                handles
                    .choose
                    .call((source.clone(), [targets.clone(), vec![id]].concat()));
            }
        }
    };
    rsx! {
        div { class: "flex flex-col gap-2",
            div { class: "flex flex-wrap items-center gap-2",
                span { class: "text-body-xs text-gray-500", "{zones.targets_label}" }
                for id in targets {
                    {chip(zones, list, id, starred.contains(id), (&source, targets), handles)}
                }
                Button {
                    aria_label: zones.add_name,
                    test_id: "add-timezone-button",
                    size: ButtonSize::Small,
                    variant: ButtonVariant::Secondary,
                    on_click: move |()| {
                        let mut adding = adding;
                        adding.toggle();
                    },
                    "{zones.add_label}"
                }
            }
            if adding() {
                div { class: "w-full tablet:w-72",
                    SearchPicker {
                        aria_label: zones.add_search_label,
                        name: "timezone-search",
                        placeholder: zones.add_search_placeholder,
                        empty: zones.empty,
                        items: items.clone(),
                        matches: zones.matches,
                        on_select: add,
                    }
                }
            }
        }
    }
}

/// A target: its city, a star that saves it for the lists, and a cross that
/// removes it.
fn chip(
    zones: &Zones,
    list: &[Zone],
    id: &String,
    is_starred: bool,
    (source, targets): (&str, &[String]),
    handles: Handles,
) -> Element {
    let city = list
        .iter()
        .find(|zone| zone.id == *id)
        .map_or_else(|| (zones.city_of)(id), |zone| zone.city.clone());
    let (star_label, star) = if is_starred {
        (format!("Remove {city} from favorites"), "★")
    } else {
        (format!("Add {city} to favorites"), "☆")
    };
    let star_colour = if is_starred {
        "text-warning"
    } else {
        "text-gray-600 hover:text-gray-400"
    };
    let remaining: Vec<String> = targets
        .iter()
        .filter(|target| *target != id)
        .cloned()
        .collect();
    let (star_id, source) = (id.clone(), source.to_owned());
    rsx! {
        span {
            key: "{id}",
            class: "flex items-center gap-1 rounded bg-gray-800 py-0.5 pl-2 text-body-xs text-gray-200",
            "{city}"
            button {
                class: "p-1 text-body-sm {star_colour}",
                r#type: "button",
                "aria-label": star_label,
                onclick: move |_| handles.star.call(star_id.clone()),
                "{star}"
            }
            button {
                class: "p-1 text-body-xs text-gray-500 hover:text-error",
                r#type: "button",
                "aria-label": "Remove {city}",
                onclick: move |_| handles.choose.call((source.clone(), remaining.clone())),
                "✕"
            }
        }
    }
}
