//! What the Tool draws, part by part, in the order `main` lays them out: the
//! five fields, a rule, the three cards, and the meta tags once there are any.
//! Whatever a visitor typed is a text node or an attribute value, so it is
//! never read as markup.

use dioxus::prelude::*;
use logic_og_preview::{Config, domain, meta_tags};
use ui::components::copy_button::CopyButton;
use ui::components::text_field::TextField;

use crate::form::Field;

mod cards;

use cards::{FacebookCard, LinkedInCard, Preview, TwitterCard};

/// The fields in `main`'s order: what each is for, the name its input has, and
/// what it suggests.
const FIELDS: [(Field, &str, &str, &str); 5] = [
    (Field::Title, "og:title", "og-title", "My Awesome Page"),
    (
        Field::Description,
        "og:description",
        "og-description",
        "A great page about awesome things",
    ),
    (
        Field::Image,
        "og:image",
        "og-image",
        "https://example.com/image.png",
    ),
    (Field::SiteName, "og:site_name", "og-site-name", "Example"),
    (Field::Url, "og:url", "og-url", "https://example.com/page"),
];

/// What a field of the form holds.
fn held(config: &Config, field: Field) -> &str {
    match field {
        Field::Title => &config.title,
        Field::Description => &config.description,
        Field::Image => &config.image,
        Field::SiteName => &config.site_name,
        Field::Url => &config.url,
    }
}

/// The whole Tool for a config, in `main`'s order. What the visitor types is
/// told to the handler, and the owner gives back a new config.
#[component]
pub(crate) fn Screen(config: Config, on_input: EventHandler<(Field, String)>) -> Element {
    let domain = domain(&config.url);
    rsx! {
        div { class: "flex w-full grow flex-col gap-4",
            div { class: "flex flex-col gap-3",
                for (field, label, name, placeholder) in FIELDS {
                    TextField {
                        key: "{name}",
                        label,
                        name,
                        placeholder,
                        value: held(&config, field).to_owned(),
                        on_input: move |value| on_input.call((field, value)),
                    }
                }
            }
            div { class: "border-t-2 border-dashed border-gray-900" }
            div { class: "grid gap-4 tablet:grid-cols-2",
                Preview { heading: "Twitter Card",
                    TwitterCard { config: config.clone(), domain: domain.clone() }
                }
                Preview { heading: "Facebook",
                    FacebookCard { config: config.clone(), domain }
                }
                Preview { heading: "LinkedIn",
                    LinkedInCard { config: config.clone() }
                }
            }
            MetaTags { tags: meta_tags(&config) }
        }
    }
}

/// The tags, in a block to copy them from. Nothing is drawn while there are
/// none, and the block is announced when it appears.
#[component]
fn MetaTags(tags: String) -> Element {
    rsx! {
        if !tags.is_empty() {
            div { class: "flex flex-col gap-2", "aria-live": "polite",
                div { class: "flex items-center gap-2",
                    span { class: "text-body-sm font-medium text-gray-400", "Meta Tags" }
                    CopyButton { label: "meta tags", value: tags.clone() }
                }
                div { class: "rounded-lg border border-gray-800 bg-gray-950 p-3",
                    pre { class: "text-sm font-mono whitespace-pre-wrap text-gray-300",
                        "{tags}"
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests;
