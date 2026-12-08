//! The home page, `main`'s `src/pages/home`. Its widgets are `ui::app`'s.

use dioxus::prelude::*;
use ui::app::{DashboardLoading, LazyDashboard, ToolViews};

use crate::crash::Crash;
use crate::head::{Metas, apply, home_head};
use crate::ported_tools::tool_view;
use crate::scroll::use_restored_scroll;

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
                LazyDashboard { views: ToolViews(tool_view) }
            }
        }
    }
}
