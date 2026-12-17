//! The app's own parts that load late: the home page's widgets, the
//! navigation drawer, the command palette, and the settings with the stars
//! they turn on, each in a wasm module of its own (ADR-0035 §7), so that what
//! only they use stays out of the main module, which every Tool page
//! downloads. The header's button that opens the palette is here too, for the
//! icon and the key it names; it is in the main module.
//!
//! They are here and not in `app` for the split to work: wasm-split 0.7.10
//! reads a `call_indirect`'s type index as a symbol index, and `app`'s symbols
//! are the low ones, so a module `app` declares comes out empty and its code
//! stays in main.
//!
//! A part is compiled only once the app turns its feature on (`app-home`,
//! `app-palette`, `app-settings`), and in this crate's tests.

mod layout;
mod overlay;
#[cfg(any(feature = "app-palette", test))]
mod palette;
mod picker;
#[cfg(any(feature = "app-palette", test))]
mod search;
#[cfg(any(feature = "app-settings", test))]
mod settings;
#[cfg(any(feature = "app-settings", test))]
mod settings_dialog;
mod sidebar;
#[cfg(any(feature = "app-settings", test))]
mod stars;
mod widgets;

#[cfg(test)]
mod tests;

use dioxus::core::CapturedError;
use dioxus::prelude::*;
use registry::ToolKey;
#[cfg(target_arch = "wasm32")]
use wasm_splitter as wasm_split;
use wasm_splitter::SplitLoaderError;

pub use self::layout::{DEFAULTS, Dashboard};
#[cfg(any(feature = "app-palette", test))]
pub use self::overlay::LazyPalette;
pub use self::overlay::LazySidebar;
#[cfg(any(feature = "app-settings", test))]
pub use self::overlay::{LazySettings, LazyStars};
#[cfg(any(feature = "app-palette", test))]
use self::palette::Palette;
#[cfg(any(feature = "app-palette", test))]
pub use self::search::SearchButton;
#[cfg(any(feature = "app-settings", test))]
pub use self::settings::Settings;
#[cfg(any(feature = "app-settings", test))]
use self::settings_dialog::SettingsDialog;
use self::sidebar::Sidebar;
#[cfg(any(feature = "app-settings", test))]
use self::stars::Stars;
pub use self::widgets::DashboardLoading;
use self::widgets::Widgets;

/// The view of a ported Tool, which only `app` knows how to build.
#[derive(Clone, Copy)]
pub struct ToolViews(pub fn(ToolKey) -> Option<Element>);

impl PartialEq for ToolViews {
    fn eq(&self, _: &Self) -> bool {
        // One app has one way to view a Tool.
        true
    }
}

/// What the drawer and the palette take.
#[derive(Clone, Copy, PartialEq)]
struct Toggle {
    open: bool,
    on_close: EventHandler<()>,
}

#[expect(non_snake_case, reason = "the module is named for its entry")]
fn DashboardEntry(views: ToolViews) -> Element {
    rsx! {
        Widgets { views }
    }
}

#[expect(non_snake_case, reason = "the module is named for its entry")]
fn SidebarEntry(Toggle { open, on_close }: Toggle) -> Element {
    rsx! {
        Sidebar { open, on_close }
    }
}

#[cfg(any(feature = "app-palette", test))]
#[expect(non_snake_case, reason = "the module is named for its entry")]
fn PaletteEntry(Toggle { open, on_close }: Toggle) -> Element {
    rsx! {
        Palette { open, on_close }
    }
}

/// What the settings module draws. One module holds both, so that reading the
/// saved settings is downloaded once.
#[cfg(any(feature = "app-settings", test))]
#[derive(Clone, Copy, PartialEq)]
enum SettingsView {
    Dialog(Toggle),
    Stars,
}

#[cfg(any(feature = "app-settings", test))]
#[expect(non_snake_case, reason = "the module is named for its entry")]
fn SettingsEntry(view: SettingsView) -> Element {
    match view {
        SettingsView::Dialog(Toggle { open, on_close }) => rsx! {
            SettingsDialog { open, on_close }
        },
        SettingsView::Stars => rsx! {
            Stars {}
        },
    }
}

/// A loader on wasm32, and the function itself on the host, which has no
/// modules (`entry`'s loader says why the host builds no `LazyLoader`).
macro_rules! module {
    ($name:ident, $module:literal, $entry:ident, $props:ty) => {
        mod $name {
            use super::*;

            #[cfg(target_arch = "wasm32")]
            static LOADER: wasm_splitter::LazyLoader<$props, Element> = wasm_splitter::lazy_loader!(
                extern $module fn $entry(props: $props) -> Element
            );

            /// Fetches the module. `false` when it failed to load.
            pub(super) async fn load() -> bool {
                #[cfg(target_arch = "wasm32")]
                return LOADER.load().await;
                #[cfg(not(target_arch = "wasm32"))]
                return true;
            }

            /// The view, once the module has loaded.
            pub(super) fn view(props: $props) -> Result<Element, SplitLoaderError> {
                #[cfg(target_arch = "wasm32")]
                return LOADER.call(props);
                #[cfg(not(target_arch = "wasm32"))]
                return Ok($entry(props));
            }
        }
    };
}

module!(widgets_module, "dashboard", DashboardEntry, ToolViews);
module!(drawer_module, "drawer", SidebarEntry, Toggle);
#[cfg(any(feature = "app-palette", test))]
module!(palette_module, "palette", PaletteEntry, Toggle);
#[cfg(any(feature = "app-settings", test))]
module!(settings_module, "settings", SettingsEntry, SettingsView);

/// The home page's widgets, in the app's [`Dashboard`] context. It suspends
/// while the module downloads, and a module that fails to download is an error
/// for the nearest `ErrorBoundary`, as for a Tool. One that loaded on an
/// earlier visit renders at once, so the scroll position can be put back.
#[component]
pub fn LazyDashboard(views: ToolViews) -> Element {
    let loaded = use_resource(widgets_module::load);
    if let Ok(view) = widgets_module::view(views) {
        return view;
    }
    if !loaded.suspend()?() {
        return Err(CapturedError::from_display(SplitLoaderError::FailedToLoad).into());
    }
    widgets_module::view(views).map_err(CapturedError::from_display)?
}
