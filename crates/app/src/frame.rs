//! The frame every page shows in, `main`'s `App.tsx`: the header, the
//! navigation drawer, the settings and `main`. The router holds it as its layout, so it
//! stays as the pages change.

use dioxus::prelude::*;
use ui::app::{LazyPalette, LazySettings, LazySidebar, LazyStars, SearchButton};

use crate::icons::{BackIcon, GearIcon, GitHubIcon, HamburgerIcon};
use crate::route::Route;
use crate::scroll::use_scroll_memory;
use crate::shortcut::use_palette_keys;

#[component]
pub(crate) fn Frame() -> Element {
    let mut menu_open = use_signal(|| false);
    let mut search_open = use_signal(|| false);
    let mut settings_open = use_signal(|| false);
    let toggle_search = use_callback(move |()| search_open.toggle());
    use_palette_keys(toggle_search);
    let scroll = use_scroll_memory();
    scroll.home_shows(use_route::<Route>() == Route::Home {});
    rsx! {
        Header {
            menu_open: menu_open(),
            on_menu: move |()| menu_open.toggle(),
            on_search: move |()| search_open.set(true),
            settings_open: settings_open(),
            on_settings: move |()| settings_open.set(true),
        }
        LazySettings {
            open: settings_open(),
            on_close: move |()| settings_open.set(false),
        }
        LazySidebar { open: menu_open(), on_close: move |()| menu_open.set(false) }
        // `isolate` is a class React never uses: the CSP run checks it, to
        // prove Tailwind scans the Rust sources.
        main {
            id: "app-shell",
            class: "bg-pixel-texture relative isolate flex grow flex-col overflow-y-auto [&>*:not(:first-child)]:relative",
            onmounted: move |event| scroll.mounted(event.data()),
            onscroll: move |event| scroll.scrolled(event.scroll_top()),
            LazyStars {}
            Outlet::<Route> {}
        }
        LazyPalette { open: search_open(), on_close: move |()| search_open.set(false) }
    }
}

#[component]
fn Header(
    menu_open: bool,
    on_menu: EventHandler<()>,
    on_search: EventHandler<()>,
    settings_open: bool,
    on_settings: EventHandler<()>,
) -> Element {
    let route = use_route::<Route>();
    rsx! {
        header { class: "relative z-30 flex h-[calc(3rem+var(--safe-area-inset-top))] shrink-0 items-center gap-2 pt-(--safe-area-inset-top) pr-[max(1rem,env(safe-area-inset-right))] pl-[max(1rem,env(safe-area-inset-left))]",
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
                SearchButton { on_click: on_search }
                a {
                    class: "flex size-10 items-center justify-center rounded text-gray-400 transition-colors hover:text-white",
                    href: "https://github.com/boengai/csr-dev-tools",
                    rel: "noopener noreferrer",
                    target: "_blank",
                    "aria-label": "GitHub repository",
                    GitHubIcon {}
                }
                button {
                    class: "flex size-10 items-center justify-center rounded text-gray-400 transition-colors hover:text-white",
                    r#type: "button",
                    "aria-expanded": "{settings_open}",
                    "aria-haspopup": "dialog",
                    "aria-label": "Settings",
                    onclick: move |_| on_settings.call(()),
                    GearIcon {}
                }
            }
        }
    }
}
