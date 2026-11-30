//! The Dioxus app: for now the router in an otherwise empty shell, and the
//! toasts.

mod head;
mod history;
mod pages;
mod ported_tools;
mod route;

use std::rc::Rc;

use dioxus::prelude::*;
use dioxus::web::WebHistory;
use ui::primitives::toast::Toaster;

use crate::head::Metas;
use crate::history::PathHistory;
use crate::route::Route;

fn main() {
    // Referenced so the linker keeps the stylesheet; dx then links it in the
    // static head (ADR-0034 §5).
    std::hint::black_box(&ui::STYLESHEET);
    // Named so `platform` is linked: dx then ships the Engine bridges its
    // asset!() calls name.
    std::hint::black_box(&platform::bridges::PROBE);
    // `#root`, not dx's default `#main`: src/index.css styles `#root`, and
    // index.html holds it, since a missing id renders into a detached element.
    LaunchBuilder::new()
        .with_cfg(
            dioxus::web::Config::new()
                .rootname("root")
                .history(Rc::new(PathHistory::new(Rc::new(WebHistory::default())))),
        )
        .launch(App);
}

#[component]
fn App() -> Element {
    // Read here, above every page, so no page has edited the head yet.
    use_context_provider(Metas::read);
    rsx! {
        // `isolate` is a class React never uses: the CSP run checks it, to prove
        // Tailwind scans the Rust sources.
        main { id: "app-shell", class: "isolate", Router::<Route> {} }
        // After `main`, as React's `ToastProvider` is. Outside the router, so
        // a toast outlives the page it was shown on.
        Toaster {}
    }
}

#[cfg(test)]
mod tests {
    use std::rc::Rc;

    use dioxus::core::Mutation;
    use dioxus::history::{History, MemoryHistory};
    use dioxus::prelude::*;
    use ui::primitives::toast;

    use super::App;
    use crate::history::PathHistory;

    /// How many text nodes `edits` give exactly `text`. The live node's
    /// "Notification " prefix keeps it from counting.
    fn drawn(edits: &[Mutation], text: &str) -> usize {
        edits
            .iter()
            .filter(|edit| match edit {
                Mutation::CreateTextNode { value, .. } | Mutation::SetText { value, .. } => {
                    value == text
                }
                _ => false,
            })
            .count()
    }

    /// The toast draws on the page, and once: one `Toaster`, outside the
    /// router, so on every page.
    #[test]
    fn a_toast_shows_once_on_the_page() {
        let browser: Rc<dyn History> = Rc::new(MemoryHistory::with_initial_path("/"));
        let history: Rc<dyn History> = Rc::new(PathHistory::new(browser));
        let mut dom = VirtualDom::new(App).with_root_context(history);
        dom.rebuild_in_place();
        let settle = |dom: &mut VirtualDom| -> Vec<Mutation> {
            (0..3)
                .flat_map(|_| dom.render_immediate_to_vec().edits)
                .collect()
        };
        settle(&mut dom);

        dom.in_scope(ScopeId::APP, || toast::success("Copied to clipboard"));
        let edits = settle(&mut dom);

        assert_eq!(drawn(&edits, "Copied to clipboard"), 1, "{edits:?}");
    }
}
