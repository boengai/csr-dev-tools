//! The command palette over every Tool, `main`'s `CommandPalette.tsx`: the
//! combobox primitive, fed from the registry, going where a pick says.

use dioxus::prelude::*;
use registry::TOOLS;

use crate::primitives::combobox::{CommandPalette, PaletteItem};

/// Every Tool, in the registry's order, as the palette lists them on `main`.
pub(super) fn items() -> Vec<PaletteItem> {
    TOOLS
        .iter()
        .map(|tool| PaletteItem {
            id: tool.key.as_str(),
            emoji: tool.emoji,
            name: tool.name,
            category: tool.category.as_str(),
        })
        .collect()
}

#[component]
pub(super) fn Palette(open: bool, on_close: EventHandler<()>) -> Element {
    let navigator = use_navigator();
    rsx! {
        CommandPalette {
            open,
            items: items(),
            on_pick: move |id| {
                navigator.push(format!("/tools/{id}"));
            },
            on_close_request: on_close,
        }
    }
}
