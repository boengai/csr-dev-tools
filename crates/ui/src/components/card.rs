//! [`Card`], `main`'s `src/components/common/card/Card.tsx`: a Tool's page,
//! or its tile on the dashboard.

use dioxus::prelude::*;

use crate::components::close_dot::{CloseDot, Closes};

/// Where a card shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CardVariant {
    /// A Tool's own page: the name is the page's heading.
    #[default]
    Page,
    /// A dashboard widget: the name is a third-level heading, and the card
    /// lifts and lights its edge under the pointer.
    Tile,
}

/// A titled card that fills its container, with the close dot before the name.
/// It fades and grows in as it mounts.
#[component]
pub fn Card(
    title: String,
    #[props(default)] variant: CardVariant,
    on_close: EventHandler<()>,
    children: Element,
) -> Element {
    let motion = match variant {
        CardVariant::Page => "transition-[opacity,scale,translate]",
        CardVariant::Tile => {
            "transition-[opacity,scale,translate,border-color,box-shadow] hover:-translate-y-0.5 hover:border-primary hover:shadow-[0_0_12px_oklch(0.55_0.22_310/0.1)]"
        }
    };
    rsx! {
        article {
            class: "relative flex size-full grow flex-col overflow-hidden rounded-card border border-gray-800 bg-gray-900",
            // `motion`'s entry on `main`: from 95%, 10 px lower and clear, over 0.3 s.
            class: "duration-300 ease-[cubic-bezier(0.4,0,0.2,1)] starting:translate-y-[10px] starting:scale-95 starting:opacity-0",
            class: "{motion}",
            div { class: "flex w-full shrink-0 items-center gap-3 border-b border-gray-800 px-4 py-2",
                CloseDot { closes: Closes::Card, on_click: on_close }
                match variant {
                    CardVariant::Page => rsx! {
                        h1 { class: "grow truncate text-body-sm text-gray-400", "{title}" }
                    },
                    CardVariant::Tile => rsx! {
                        h3 { class: "grow truncate text-body-sm text-gray-400", "{title}" }
                    },
                }
            }
            div { class: "flex size-full grow flex-col overflow-y-auto p-4", {children} }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::templates::templates;

    #[test]
    fn a_page_card_is_headed_h1_and_a_tile_h3() {
        fn page() -> Element {
            rsx! {
                Card { title: "URL Parser", on_close: move |()| {} }
            }
        }
        fn tile() -> Element {
            rsx! {
                Card {
                    title: "URL Parser",
                    variant: CardVariant::Tile,
                    on_close: move |()| {},
                }
            }
        }
        for (app, heading, other) in [(page as fn() -> Element, "h1", "h3"), (tile, "h3", "h1")] {
            let tags = templates(app).tags;
            assert!(tags.contains(&heading), "{tags:?}");
            assert!(!tags.contains(&other), "{tags:?}");
        }
    }
}
