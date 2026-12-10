//! The saved dashboard layout, app-wide as `main`'s `usePersistFeatureLayout`
//! store is: loaded when the home page is first opened, and kept for as long
//! as the app runs.

use dioxus::prelude::*;
use persist::{Layout, LayoutTools};
use registry::{RENAMED_KEYS, StorageKey, TOOLS, ToolKey};

use crate::shells::local_store::LocalStore;

/// The layout nothing has changed, `usePersistFeatureLayout`'s own value.
pub const DEFAULTS: [ToolKey; 6] = [
    ToolKey::JsonFormatter,
    ToolKey::UuidGenerator,
    ToolKey::Base64Codec,
    ToolKey::JwtDecoder,
    ToolKey::UnixTimestamp,
    ToolKey::RegexTester,
];

fn load() -> Layout {
    let known: Vec<&str> = TOOLS.iter().map(|tool| tool.key.as_str()).collect();
    let renamed: Vec<(&str, &str)> = RENAMED_KEYS
        .iter()
        .map(|(old, current)| (*old, current.as_str()))
        .collect();
    let tools = LayoutTools {
        known: &known,
        renamed: &renamed,
        defaults: &DEFAULTS.map(ToolKey::as_str),
    };
    Layout::load(&LocalStore, StorageKey::FEATURE_LAYOUT.as_str(), &tools)
}

/// The app's layout; `None` until the home page is first opened.
#[derive(Clone, Copy, PartialEq)]
pub struct Dashboard(Signal<Option<Layout>>);

impl Dashboard {
    /// For the app's root to provide.
    pub fn unopened() -> Self {
        Self(Signal::new(None))
    }

    /// The Tool in a widget. `None` for a closed one.
    pub(super) fn tool_at(self, position: u32) -> Option<ToolKey> {
        let layout = self.0.read();
        let key = layout.as_ref()?.slot(position)?;
        TOOLS
            .iter()
            .map(|tool| tool.key)
            .find(|tool| tool.as_str() == key)
    }

    /// The Tools now open in the widgets, in position order. Empty until the
    /// home page is first opened. A hand-edited layout may hold a Tool twice, and
    /// so may this. It reads the layout's signal, so call it where the caller
    /// should re-render when the layout changes (a component or a memo).
    pub fn open_tools(self) -> Vec<ToolKey> {
        (0..super::widgets::WIDGETS)
            .filter_map(|position| self.tool_at(position))
            .collect()
    }

    /// Puts a Tool in a widget, or closes it, and saves the layout.
    pub(super) fn set(mut self, position: u32, tool: Option<ToolKey>) {
        if let Some(layout) = self.0.write().as_mut() {
            layout.set_slot(position, tool.map(ToolKey::as_str));
            // A failed write is swallowed: the layout in memory stays in use
            // (ADR-0032 decision 7).
            layout.save(&LocalStore).ok();
        }
    }
}

pub(super) fn use_dashboard() -> Dashboard {
    let mut dashboard = use_context::<Dashboard>();
    use_hook(move || {
        if dashboard.0.peek().is_none() {
            dashboard.0.set(Some(load()));
        }
    });
    dashboard
}
