//! The Dioxus app: for now the router in an otherwise empty shell, and the
//! toasts.

mod console_log;
mod crash;
mod frame;
#[cfg(test)]
mod frame_tests;
mod head;
mod history;
mod home;
mod icons;
mod pages;
mod ported_tools;
mod route;
mod scroll;
mod shortcut;
#[cfg(test)]
mod test_dom;

use std::rc::Rc;

use dioxus::prelude::*;
use dioxus::web::WebHistory;
use ui::app::{Dashboard, Settings};
use ui::primitives::toast::Toaster;

use crate::head::Metas;
use crate::history::PathHistory;
use crate::route::Route;

fn main() {
    // First, so whatever Dioxus or a page warns of from here on is printed.
    console_log::install();
    // Referenced so the linker keeps the stylesheet; dx then links it in the
    // static head (ADR-0034 §5).
    std::hint::black_box(&ui::STYLESHEET);
    // Named so `platform` is linked: dx then ships the Engine bridges its
    // asset!() calls name.
    std::hint::black_box(&platform::bridges::PROBE);
    // Called so `log`'s zero-sized `NOP` stays in the main module: a Tool whose
    // module alone reaches `log` (Combine PDF, through lopdf) leaves it unused
    // there, and wasm-split fails the build on a zero-sized data symbol it
    // would wipe ("Failed to find data symbol").
    std::hint::black_box(log::logger());
    // `#root`, not dx's default `#main`: theme.css styles `#root`, and
    // index.html holds it, since a missing id renders into a detached element.
    let history = PathHistory::new(Rc::new(WebHistory::default()));
    LaunchBuilder::new()
        .with_context(history.arrival())
        .with_cfg(
            dioxus::web::Config::new()
                .rootname("root")
                .history(Rc::new(history)),
        )
        .launch(App);
}

#[component]
fn App() -> Element {
    // Read here, above every page, so no page has edited the head yet.
    use_context_provider(Metas::read);
    use_context_provider(Dashboard::unopened);
    use_context_provider(Settings::unread);
    rsx! {
        Router::<Route> {}
        // After `main`, as React's `ToastProvider` is. Outside the router, so
        // a toast outlives the page it was shown on.
        Toaster {}
    }
}

#[cfg(test)]
mod tests {
    use std::rc::Rc;

    use dioxus::history::{History, MemoryHistory};
    use dioxus::prelude::*;
    use ui::primitives::toast;

    use super::App;
    use crate::history::PathHistory;
    use crate::test_dom::{Dom, ROOT};

    /// The toast draws once, in a notifications region that is the next
    /// element after `main` under `#root`, where React's `ToastProvider`
    /// puts it: one `Toaster`, outside the router, so on every page.
    #[test]
    fn a_toast_shows_once_after_main() {
        let browser: Rc<dyn History> = Rc::new(MemoryHistory::with_initial_path("/"));
        let history: Rc<dyn History> = Rc::new(PathHistory::new(browser));
        let mut vdom = VirtualDom::new(App).with_root_context(history);
        let mut dom = Dom::new();
        vdom.rebuild(&mut dom);
        let settle = |vdom: &mut VirtualDom, dom: &mut Dom| {
            for _ in 0..3 {
                vdom.render_immediate(dom);
            }
        };
        settle(&mut vdom, &mut dom);

        vdom.in_scope(ScopeId::APP, || toast::success("Copied to clipboard"));
        settle(&mut vdom, &mut dom);

        let top = dom.elements(ROOT);
        let names: Vec<String> = top.iter().map(|&node| dom.describe(node)).collect();
        assert_eq!(
            names,
            [
                "header",
                "main#app-shell",
                "div[role=region]",
                "span[role=status]"
            ]
        );
        let region = top[2];
        assert_eq!(
            dom.attribute(region, "aria-label"),
            Some("Notifications (F8)")
        );
        assert_eq!(dom.count_text(ROOT, "Copied to clipboard"), 1);
        assert_eq!(dom.count_text(region, "Copied to clipboard"), 1);
    }
}
