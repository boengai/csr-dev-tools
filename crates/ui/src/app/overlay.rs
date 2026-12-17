//! The drawer, the palette, the settings and the stars, each fetched when it
//! is first wanted.

use dioxus::prelude::*;
use wasm_splitter::SplitLoaderError;

#[cfg(any(feature = "app-palette", test))]
use super::palette_module;
#[cfg(any(feature = "app-settings", test))]
use super::{Settings, SettingsView, settings_module};
use super::{Toggle, drawer_module};
use crate::primitives::toast;

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Part {
    Drawer,
    #[cfg(any(feature = "app-palette", test))]
    Palette,
    #[cfg(any(feature = "app-settings", test))]
    Settings,
    #[cfg(any(feature = "app-settings", test))]
    Stars,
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
            #[cfg(any(feature = "app-settings", test))]
            Self::Settings | Self::Stars => settings_module::load().await,
            #[cfg(test)]
            Self::Broken => false,
        }
    }

    fn view(self, toggle: Toggle) -> Result<Element, SplitLoaderError> {
        match self {
            Self::Drawer => drawer_module::view(toggle),
            #[cfg(any(feature = "app-palette", test))]
            Self::Palette => palette_module::view(toggle),
            #[cfg(any(feature = "app-settings", test))]
            Self::Settings => settings_module::view(SettingsView::Dialog(toggle)),
            #[cfg(any(feature = "app-settings", test))]
            Self::Stars => settings_module::view(SettingsView::Stars),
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
            #[cfg(any(feature = "app-settings", test))]
            Self::Settings => "Couldn't load the settings. Reload the page to try again.",
            #[cfg(any(feature = "app-settings", test))]
            Self::Stars => "Couldn't load the background animation. Reload the page to try again.",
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

/// The Settings dialog. The owner holds `open`, and sets it to `false` when
/// `on_close` asks. It reads the app's [`Settings`] context.
#[cfg(any(feature = "app-settings", test))]
#[component]
pub fn LazySettings(open: bool, on_close: EventHandler<()>) -> Element {
    rsx! {
        LazyPart { part: Part::Settings, open, on_close }
    }
}

/// The stars behind the page, while the app's [`Settings`] have them on. Their
/// module is not fetched for a visitor who never turned them on.
#[cfg(any(feature = "app-settings", test))]
#[component]
pub fn LazyStars() -> Element {
    let open = use_context::<Settings>().may_animate();
    rsx! {
        LazyPart { part: Part::Stars, open, on_close: move |()| {} }
    }
}
