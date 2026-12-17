//! The header's button that opens the command palette, `main`'s `App.tsx`.

use dioxus::prelude::*;

use crate::components::icons::SearchIcon;
use crate::mod_key::on_apple;

#[component]
pub fn SearchButton(on_click: EventHandler<()>) -> Element {
    let modifier = use_hook(|| if on_apple() { "⌘" } else { "Ctrl+" });
    rsx! {
        button {
            class: "flex items-center gap-2 rounded px-2 py-1 text-gray-400 transition-colors hover:text-white",
            r#type: "button",
            onclick: move |_| on_click.call(()),
            SearchIcon {}
            span { class: "text-body-xs", "Search" }
            kbd { class: "hidden rounded-sm border border-gray-800 bg-gray-950 px-1.5 py-0.5 text-body-xs tablet:inline-block",
                "{modifier}K"
            }
        }
    }
}
