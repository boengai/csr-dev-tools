#![doc = include_str!("combobox.md")]

mod body;
mod search;

use dioxus::prelude::*;

use self::body::Body;
use crate::primitives::modal_frame::{ModalFrame, Shape};

const TITLE_ID: &str = "command-palette-title";
const DESCRIPTION_ID: &str = "command-palette-description";

/// One thing the palette finds: a Tool.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PaletteItem {
    /// What a pick hands the owner. Unique among the items: it is part of the
    /// option's element id.
    pub id: &'static str,
    pub emoji: &'static str,
    pub name: &'static str,
    /// Shown after the name, and searched as the name is.
    pub category: &'static str,
}

/// The command palette: a modal search field that picks one of `items`. There
/// is one on a page. The owner holds `open`: it sets it to `false` when
/// `on_close_request` asks.
///
/// ```no_run
/// # use dioxus::prelude::*;
/// # use ui::primitives::combobox::{CommandPalette, PaletteItem};
/// fn palette() -> Element {
///     let items = vec![PaletteItem {
///         id: "uuid-generator",
///         emoji: "🆔",
///         name: "UUID Generator",
///         category: "Generator",
///     }];
///     rsx! {
///         CommandPalette { open: true, items, on_pick: move |_| {}, on_close_request: move |()| {} }
///     }
/// }
/// ```
///
/// Like every common component, it takes no class (ADR-0034 §5):
///
/// ```compile_fail
/// # use dioxus::prelude::*;
/// # use ui::primitives::combobox::CommandPalette;
/// fn palette() -> Element {
///     rsx! {
///         CommandPalette { open: true, items: Vec::new(), on_pick: move |_| {}, on_close_request: move |()| {}, class: "unstyled" }
///     }
/// }
/// ```
#[component]
pub fn CommandPalette(
    open: bool,
    items: Vec<PaletteItem>,
    /// The picked item's `id`, told after the owner was asked to close.
    on_pick: EventHandler<&'static str>,
    on_close_request: EventHandler<()>,
) -> Element {
    rsx! {
        ModalFrame {
            open,
            shape: Shape::Palette,
            labelled_by: TITLE_ID,
            described_by: Some(DESCRIPTION_ID.to_owned()),
            on_close_request,
            on_after_close: move |()| {},
            h2 { id: TITLE_ID, class: "sr-only", "Search tools" }
            p { id: DESCRIPTION_ID, class: "sr-only",
                "Search the catalog of developer tools. Use arrow keys to navigate, Enter to open."
            }
            // Mounted only while the frame is, so every opening starts afresh.
            Body { open, items, on_pick }
        }
    }
}

#[cfg(test)]
mod tests;
