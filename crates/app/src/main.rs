//! The Dioxus app: for now the router in an otherwise empty shell, and the
//! toasts.

mod crash;
mod head;
mod history;
mod pages;
mod ported_tools;
mod route;
#[cfg(test)]
mod test_dom;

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
        // `main`'s classes on `main`, so a page fills the height below the
        // header. `isolate` is a class React never uses: the CSP run checks
        // it, to prove Tailwind scans the Rust sources.
        main {
            id: "app-shell",
            class: "bg-pixel-texture relative isolate flex grow flex-col overflow-y-auto [&>*:not(:first-child)]:relative",
            Router::<Route> {}
        }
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
            ["main#app-shell", "div[role=region]", "span[role=status]"]
        );
        let region = top[1];
        assert_eq!(
            dom.attribute(region, "aria-label"),
            Some("Notifications (F8)")
        );
        assert_eq!(dom.count_text(ROOT, "Copied to clipboard"), 1);
        assert_eq!(dom.count_text(region, "Copied to clipboard"), 1);
    }
}

/// `ui`'s `CopyButton` across an unmount, here because only the app has a
/// test DOM to click in.
#[cfg(test)]
mod copy_button_tests {
    use std::cell::Cell;
    use std::rc::Rc;

    use dioxus::prelude::*;
    use ui::components::copy_button::CopyButton;
    use ui::primitives::toast::Toaster;

    use crate::test_dom::click::click;
    use crate::test_dom::{Dom, ROOT};

    /// Whether the Tool, and its Copy button, is still open.
    #[derive(Clone)]
    struct Open(Rc<Cell<bool>>);

    /// The Tool closes in the same turn as the copy, before the clipboard
    /// answers: the toast still says how the copy went, as on `main`, where
    /// the awaited write toasts whatever became of its button. The host has no
    /// clipboard, so the answer is the failure toast.
    #[test]
    fn closing_the_tool_mid_copy_still_toasts_the_answer() {
        let open = Open(Rc::new(Cell::new(true)));
        let mut vdom = VirtualDom::new(|| {
            let open = use_context::<Open>().0.get();
            rsx! {
                if open {
                    CopyButton { label: "Hostname", value: "example.com" }
                }
                Toaster {}
            }
        })
        .with_root_context(open.clone());
        let mut dom = Dom::new();
        vdom.rebuild(&mut dom);
        for _ in 0..3 {
            vdom.render_immediate(&mut dom);
        }

        let copy = dom
            .labelled_button(ROOT, "Copy Hostname to clipboard")
            .unwrap();
        click(&vdom, &dom, copy);
        open.0.set(false);
        vdom.mark_dirty(ScopeId::APP);
        for _ in 0..3 {
            vdom.render_immediate(&mut dom);
        }

        assert_eq!(
            dom.labelled_button(ROOT, "Copy Hostname to clipboard"),
            None
        );
        assert_eq!(dom.count_text(ROOT, "Failed to copy to clipboard"), 1);
    }
}
