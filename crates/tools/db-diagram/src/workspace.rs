//! The open dialog: the toolbar, then the canvas with at most one panel beside
//! it. It owns the editor, and gives the parts what they share.

use dioxus::prelude::*;

use crate::canvas::{Canvas, use_canvas_state};
use crate::panels::{OpenPanel, Panels};
use crate::session::use_session;
use crate::toolbar::Toolbar;

#[component]
pub(crate) fn Workspace() -> Element {
    let session = use_session();
    let canvas = use_canvas_state(session);
    let panel = use_signal(|| None);
    use_context_provider(|| session);
    use_context_provider(|| canvas);
    use_context_provider(|| Panels(panel));
    rsx! {
        div { class: "flex h-full min-h-0 w-full grow flex-col",
            Toolbar {}
            div { class: "flex min-h-0 flex-1 overflow-hidden",
                Canvas {}
                OpenPanel {}
            }
        }
    }
}
