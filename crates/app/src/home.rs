//! The home page, `main`'s `src/pages/home`. Its widgets are `ui::app`'s.

use bundle_home_widgets::HomeWidget;
use dioxus::prelude::*;
use registry::ToolKey;
use ui::app::{Dashboard, DashboardLoading, LazyDashboard, ToolViews};

use crate::crash::Crash;
use crate::head::{Metas, apply, home_head};
use crate::ported_tools::tool_view;
use crate::scroll::use_restored_scroll;

/// A widget's Tool: from the shared module when the layout holds at least
/// `bundle_home_widgets::SHARE_AT_LEAST` of its Tools, else from the Tool's own
/// module, as on its page. Decided once, when the widget first renders.
fn home_view(key: ToolKey) -> Option<Element> {
    let dashboard = use_context::<Dashboard>();
    let shared = use_hook(|| bundle_home_widgets::serves(key, &dashboard.open_tools()));
    if shared {
        return Some(rsx! {
            HomeWidget { tool: key }
        });
    }
    tool_view(key)
}

#[component]
pub(crate) fn Home() -> Element {
    let loaded = use_context::<Metas>();
    use_effect(move || apply(&home_head(loaded.clone())));
    use_restored_scroll();
    // A Tool that fails to load takes the page, as on `main`.
    rsx! {
        ErrorBoundary {
            handle_error: |errors| rsx! {
                Crash { errors }
            },
            SuspenseBoundary {
                fallback: |_| rsx! {
                    DashboardLoading {}
                },
                LazyDashboard { views: ToolViews(home_view) }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use ui::app::DEFAULTS;

    /// The module holds the six Tools a first visit shows. The stamper's
    /// `HOME_WIDGETS` is held against `DEFAULTS` in its own spec.
    #[test]
    fn home_widgets_are_the_defaults() {
        assert_eq!(bundle_home_widgets::WIDGETS, DEFAULTS);
    }

    /// A layout nothing has changed shares the module, so a first visit loads
    /// one module for its six widgets.
    #[test]
    fn the_default_layout_shares_the_module() {
        assert!(bundle_home_widgets::shared_by(&DEFAULTS));
    }
}
