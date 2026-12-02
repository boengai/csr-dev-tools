//! The three cards, as `main`'s `OgPreview.tsx` draws them. Each shows what is
//! typed where there is something, and a stand-in where there is not.

use dioxus::prelude::*;
use logic_og_preview::{Config, domain};

/// What a card says for a field that is empty: `value || stand_in`.
fn or<'a>(value: &'a str, stand_in: &'a str) -> &'a str {
    if value.is_empty() { stand_in } else { value }
}

/// What the image's place says while no image is given.
pub(super) const NO_IMAGE: &str = "🖼️ Image Preview";
pub(super) const NO_TITLE: &str = "Page Title";
pub(super) const NO_DESCRIPTION: &str = "Page description...";
pub(super) const NO_SITE: &str = "Source";

/// A network's heading over its card.
#[component]
pub(super) fn Preview(heading: &'static str, children: Element) -> Element {
    rsx! {
        div { class: "flex flex-col gap-2",
            h3 { class: "text-body-sm font-medium text-gray-300", "{heading}" }
            {children}
        }
    }
}

/// The image's place: the address typed, as a label. Nothing is loaded from
/// it, so a card cannot be made to fetch a page's image.
#[component]
fn ImagePlaceholder(label: String) -> Element {
    rsx! {
        div { class: "flex aspect-video w-full items-center justify-center bg-gray-800 text-body-xs text-gray-500",
            "{or(&label, NO_IMAGE)}"
        }
    }
}

#[component]
pub(super) fn TwitterCard(config: Config) -> Element {
    rsx! {
        div { class: "flex flex-col overflow-hidden rounded-xl border border-gray-700",
            ImagePlaceholder { label: config.image.clone() }
            div { class: "flex flex-col gap-0.5 p-3",
                span { class: "truncate text-body-sm font-bold text-gray-200",
                    "{or(&config.title, NO_TITLE)}"
                }
                span { class: "line-clamp-2 text-body-xs text-gray-400",
                    "{or(&config.description, NO_DESCRIPTION)}"
                }
                span { class: "text-body-xs text-gray-500", "{domain(&config.url)}" }
            }
        }
    }
}

#[component]
pub(super) fn FacebookCard(config: Config) -> Element {
    rsx! {
        div { class: "flex flex-col overflow-hidden border border-gray-700",
            ImagePlaceholder { label: config.image.clone() }
            div { class: "flex flex-col gap-0.5 bg-gray-900 p-3",
                span { class: "text-body-xs text-gray-500 uppercase", "{domain(&config.url)}" }
                span { class: "truncate text-body-sm font-bold text-blue-400",
                    "{or(&config.title, NO_TITLE)}"
                }
                span { class: "line-clamp-2 text-body-xs text-gray-400",
                    "{or(&config.description, NO_DESCRIPTION)}"
                }
            }
        }
    }
}

#[component]
pub(super) fn LinkedInCard(config: Config) -> Element {
    rsx! {
        div { class: "flex flex-col overflow-hidden rounded-lg border border-gray-700",
            ImagePlaceholder { label: config.image.clone() }
            div { class: "flex flex-col gap-0.5 p-3",
                span { class: "truncate text-body-sm font-bold text-gray-200",
                    "{or(&config.title, NO_TITLE)}"
                }
                span { class: "text-body-xs text-gray-500", "{or(&config.site_name, NO_SITE)}" }
            }
        }
    }
}
