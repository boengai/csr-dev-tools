//! The drawer and the palette, each fetched when it is first opened.

use dioxus::prelude::*;
use wasm_splitter::SplitLoaderError;

#[cfg(any(feature = "app-palette", test))]
use super::palette_module;
use super::{Toggle, drawer_module};
use crate::primitives::toast;

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Part {
    Drawer,
    #[cfg(any(feature = "app-palette", test))]
    Palette,
    /// For the tests: a part whose module never arrives, which no host build
    /// would otherwise have.
    #[cfg(test)]
    Broken,
}

impl Part {
    async fn load(self) -> bool {
        match self {
            Self::Drawer => drawer_module::load().await,
            #[cfg(any(feature = "app-palette", test))]
            Self::Palette => palette_module::load().await,
            #[cfg(test)]
            Self::Broken => false,
        }
    }

    fn view(self, toggle: Toggle) -> Result<Element, SplitLoaderError> {
        match self {
            Self::Drawer => drawer_module::view(toggle),
            #[cfg(any(feature = "app-palette", test))]
            Self::Palette => palette_module::view(toggle),
            #[cfg(test)]
            Self::Broken => Err(SplitLoaderError::FailedToLoad),
        }
    }

    /// What a failed download says. The loader keeps the failure, so only a
    /// reload fetches the module again.
    pub(super) fn failure(self) -> &'static str {
        match self {
            Self::Drawer => "Couldn't load the navigation. Reload the page to try again.",
            #[cfg(any(feature = "app-palette", test))]
            Self::Palette => "Couldn't load the search. Reload the page to try again.",
            #[cfg(test)]
            Self::Broken => "Couldn't load it.",
        }
    }
}

/// Nothing until it is first opened and its module has arrived; mounted from
/// then on, so a close plays its exit. A module that fails to download says so
/// in a toast, and asks the owner to close: the control that opened it must
/// not stay pressed with nothing on screen.
#[component]
pub(super) fn LazyPart(part: Part, open: bool, on_close: EventHandler<()>) -> Element {
    let mut loaded = use_signal(|| false);
    use_effect(use_reactive!(|open| {
        if open {
            spawn(async move {
                if part.load().await {
                    loaded.set(true);
                } else {
                    toast::error(part.failure());
                    on_close.call(());
                }
            });
        }
    }));
    if !loaded() {
        return rsx! {};
    }
    part.view(Toggle { open, on_close })
        .unwrap_or_else(|_| rsx! {})
}

/// The navigation drawer: home, then every Tool under its category. The owner
/// holds `open`, and sets it to `false` when `on_close` asks.
#[component]
pub fn LazySidebar(open: bool, on_close: EventHandler<()>) -> Element {
    rsx! {
        LazyPart { part: Part::Drawer, open, on_close }
    }
}

/// The command palette over every Tool; a pick goes to the Tool's page. The
/// owner holds `open`, and sets it to `false` when `on_close` asks.
#[cfg(any(feature = "app-palette", test))]
#[component]
pub fn LazyPalette(open: bool, on_close: EventHandler<()>) -> Element {
    rsx! {
        LazyPart { part: Part::Palette, open, on_close }
    }
}
