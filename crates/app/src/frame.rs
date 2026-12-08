//! The frame every page shows in, `main`'s `App.tsx`: the header, the
//! navigation drawer and `main`. The router holds it as its layout, so it
//! stays as the pages change.

use dioxus::prelude::*;
use ui::app::LazySidebar;

use crate::icons::{BackIcon, GitHubIcon, HamburgerIcon};
use crate::route::Route;
use crate::scroll::use_scroll_memory;

#[component]
pub(crate) fn Frame() -> Element {
    let mut menu_open = use_signal(|| false);
    let scroll = use_scroll_memory();
    scroll.home_shows(use_route::<Route>() == Route::Home {});
    rsx! {
        Header { menu_open: menu_open(), on_menu: move |()| menu_open.toggle() }
        LazySidebar { open: menu_open(), on_close: move |()| menu_open.set(false) }
        // `isolate` is a class React never uses: the CSP run checks it, to
        // prove Tailwind scans the Rust sources.
        main {
            id: "app-shell",
            class: "bg-pixel-texture relative isolate flex grow flex-col overflow-y-auto [&>*:not(:first-child)]:relative",
            onmounted: move |event| scroll.mounted(event.data()),
            onscroll: move |event| scroll.scrolled(event.scroll_top()),
            Outlet::<Route> {}
        }
    }
}

#[component]
fn Header(menu_open: bool, on_menu: EventHandler<()>) -> Element {
    let route = use_route::<Route>();
    rsx! {
        header { class: "relative z-30 flex h-12 shrink-0 items-center gap-2 px-4 pt-(--safe-area-inset-top)",
            button {
                class: "flex size-10 items-center justify-center rounded text-gray-400 transition-colors hover:text-white",
                r#type: "button",
                "aria-expanded": "{menu_open}",
                "aria-label": "Toggle navigation",
                onclick: move |_| on_menu.call(()),
                HamburgerIcon {}
            }
            if matches!(route, Route::Tool { .. }) {
                Link {
                    class: "flex items-center gap-1 rounded px-2 py-1 text-gray-400 transition-colors hover:text-white",
                    to: Route::Home {},
                    "aria-label": "Back to home",
                    BackIcon {}
                    span { "🏠" }
                }
            }
            div { class: "ml-auto flex items-center gap-2",
                a {
                    class: "flex size-10 items-center justify-center rounded text-gray-400 transition-colors hover:text-white",
                    href: "https://github.com/boengai/csr-dev-tools",
                    rel: "noopener noreferrer",
                    target: "_blank",
                    "aria-label": "GitHub repository",
                    GitHubIcon {}
                }
            }
        }
    }
}
