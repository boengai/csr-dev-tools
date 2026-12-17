//! [`LazyTool`]: a Tool's view, once its module has loaded (ADR-0035 §7). The
//! Tool routes render every Tool through it, so its code is shared, not one
//! copy per Tool.

use std::future::Future;
use std::pin::Pin;

use dioxus::core::CapturedError;
use dioxus::prelude::*;

use super::{LayoutMarker, ToolEntry};

/// A [`ToolEntry`] of any layout, as [`LazyTool`] takes it.
#[derive(Clone, Copy)]
pub struct LoadedLater(&'static dyn Load);

impl PartialEq for LoadedLater {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::addr_eq(self.0, other.0)
    }
}

impl<L: LayoutMarker + 'static> ToolEntry<L> {
    /// The entry, for [`LazyTool`].
    pub fn later(&'static self) -> LoadedLater {
        LoadedLater(self)
    }
}

trait Load {
    fn load(&'static self) -> Pin<Box<dyn Future<Output = bool>>>;
    /// The view, or why there is none: the module has not loaded, or failed to.
    fn view(&'static self) -> Element;
}

impl<L: LayoutMarker + 'static> Load for ToolEntry<L> {
    fn load(&'static self) -> Pin<Box<dyn Future<Output = bool>>> {
        Box::pin(ToolEntry::load(self))
    }

    fn view(&'static self) -> Element {
        self.call(())
            .map_err(CapturedError::from_display)?
            .into_element()
    }
}

/// The Tool, once its module has downloaded. Until then it suspends, so the
/// nearest `SuspenseBoundary` shows its loading indicator, as React's
/// `Suspense` does for a `lazy()` Tool on `main`. A module that loaded on an
/// earlier visit renders at once, as a resolved `lazy()` does. A module that
/// fails to download is an error for the nearest `ErrorBoundary` (issue 371),
/// as the rejected import is on `main`.
#[component]
pub fn LazyTool(entry: LoadedLater) -> Element {
    let loaded = use_resource(move || entry.0.load());
    let view = entry.0.view();
    if view.is_ok() {
        return view;
    }
    if !loaded.suspend()?() {
        return Err(
            CapturedError::from_display(wasm_splitter::SplitLoaderError::FailedToLoad).into(),
        );
    }
    view
}
