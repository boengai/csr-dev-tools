//! The output pane: the groups of files as cards that download them, as a grid
//! or as tabs, and the text with Copy in its label (`main`'s `FileAssetGroups`
//! and `FileTextOutputs`).

use std::rc::Rc;

use dioxus::prelude::*;

use super::made::{Made, MadeAsset, MadeGroup};
use super::save::save_one;
use crate::primitives::tabs::{TabItem, Tabs};
use crate::shells::file_processor::work::text_block;

/// The result, or what stands in its place: `empty` is the placeholder, or the
/// Process button's label while the first run is awaited. What is on show stays
/// while the next run is awaited, and says so.
pub(super) fn output(made: Option<&Made>, empty: &str, pending: bool) -> Element {
    rsx! {
        div {
            class: "flex grow flex-col gap-4 overflow-y-auto tablet:min-h-0",
            "aria-busy": "{pending}",
            "aria-live": "polite",
            "data-has-value": made.is_some().then_some(""),
            if let Some(made) = made {
                {groups(made.groups())}
                for text in made.texts() {
                    {text_block(&text.block)}
                }
            } else {
                p {
                    class: "flex grow items-center justify-center p-4 text-center text-body-sm text-gray-500",
                    "data-slot": "output-placeholder",
                    "{empty}"
                }
            }
        }
    }
}

/// One group as a plain grid under its label, several as tabs.
fn groups(groups: &[MadeGroup]) -> Element {
    match groups {
        [] => rsx! {},
        [only] => rsx! {
            section { "aria-label": only.label, class: "flex flex-col gap-2",
                p { class: "text-body-sm font-medium text-gray-300", "{only.label}" }
                {grid(&only.assets)}
            }
        },
        several => {
            // By place, not label: two groups may share one.
            let items: Vec<TabItem> = (several.iter().enumerate())
                .map(|(place, group)| {
                    TabItem::new(place.to_string(), group.label, grid(&group.assets))
                })
                .collect();
            // Tabs of other labels start again on the first.
            let key = several
                .iter()
                .map(|group| group.label)
                .collect::<Vec<_>>()
                .join("\n");
            rsx! {
                Tabs { key: "{key}", items }
            }
        }
    }
}

fn grid(assets: &[Rc<MadeAsset>]) -> Element {
    rsx! {
        div { class: "grid grid-cols-3 gap-3 tablet:grid-cols-4 desktop:grid-cols-6",
            for (index, made) in assets.iter().enumerate() {
                {card(index, made)}
            }
        }
    }
}

/// A button that downloads the file, with its thumbnail and what it is.
fn card(index: usize, made: &Rc<MadeAsset>) -> Element {
    let asset = made.asset();
    let (name, caption) = (&asset.name, &asset.caption);
    let saved = Rc::clone(made);
    rsx! {
        button {
            key: "{index}",
            class: "flex cursor-pointer flex-col items-center gap-1 rounded border border-gray-800 p-2 transition-colors hover:border-gray-600",
            "aria-label": "Download {name}",
            r#type: "button",
            title: "Download {name}",
            onclick: move |_| save_one(saved.asset()),
            span { class: "bg-grid-texture flex size-18 items-center justify-center rounded p-1",
                if let Some(url) = made.url() {
                    img {
                        class: "max-h-16 max-w-16 object-contain",
                        alt: "{caption}",
                        src: "{url}",
                    }
                }
            }
            span { class: "text-center text-body-xs text-gray-400", "{caption}" }
            for (line, text) in asset.details.iter().enumerate() {
                span {
                    key: "{line}",
                    class: "text-center text-body-xs text-gray-500",
                    "{text}"
                }
            }
        }
    }
}
