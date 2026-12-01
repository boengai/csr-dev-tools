//! What each route renders. A URL with nothing to show goes home, as on React:
//! an unknown path, an unknown key, and a Tool that is not ported.

use dioxus::prelude::*;
use registry::{TOOLS, ToolKey};
use ui::components::card::Card;
use ui::components::noto_emoji::{Emoji, NotoEmoji};
use ui::frame::presentation::ToolPresentation;

use crate::crash::Crash;
use crate::head::{Metas, apply, home_head, tool_head};
use crate::ported_tools::tool_view;
use crate::route::Route;

#[component]
pub(crate) fn Home() -> Element {
    let loaded = use_context::<Metas>();
    use_effect(move || apply(&home_head(loaded.clone())));
    rsx! {}
}

#[component]
pub(crate) fn Tool(slug: String) -> Element {
    match tool_key(&slug).and_then(|key| Some((key, tool_view(key)?))) {
        Some((tool, view)) => rsx! {
            ToolPage { tool, {view} }
        },
        None => rsx! {
            GoHome {}
        },
    }
}

/// The Tool inline, as `main`'s `ToolsPage` draws it (ADR-0029). The head
/// changes at once, without waiting for the Tool (issue 26).
#[component]
fn ToolPage(tool: ToolKey, children: Element) -> Element {
    use_effect(use_reactive!(|tool| apply(&tool_head(tool.tool()))));
    let navigator = use_navigator();
    rsx! {
        PageBoundary { tool,
            PageCard {
                title: tool.tool().name,
                on_close: move |()| {
                    navigator.push(Route::Home {});
                },
                {children}
            }
        }
    }
}

/// A Tool that fails to load takes the page, as the failed import does on
/// `main`, until the user leaves it: for home, or straight for another Tool's
/// page, since `main`'s router resets its error boundary on every navigation.
#[component]
pub(crate) fn PageBoundary(tool: ToolKey, children: Element) -> Element {
    // Keyed in a list of one: Dioxus compares keys among siblings only, never
    // on a component's root, so a root boundary would outlive the Tool.
    rsx! {
        for tool in [tool] {
            ErrorBoundary {
                key: "{tool.as_str()}",
                handle_error: |errors| rsx! {
                    Crash { errors }
                },
                {children.clone()}
            }
        }
    }
}

/// The card that holds the Tool's name, with the flying saucer in its place
/// until the Tool's module has loaded. The Tool sees the page presentation.
#[component]
pub(crate) fn PageCard(title: String, on_close: EventHandler<()>, children: Element) -> Element {
    // The Tool's frame registers the reset it would run as its dialog closed;
    // the close dot runs it before leaving, so closing is still "done".
    let mut reset = use_signal(|| None::<EventHandler<()>>);
    let register_reset = use_callback(move |handler| reset.set(handler));
    use_context_provider(|| ToolPresentation::Page { register_reset });
    let on_close = move |()| {
        if let Some(reset) = reset() {
            reset.call(());
        }
        on_close.call(());
    };
    rsx! {
        div { class: "flex min-h-0 grow flex-col p-2 pb-[calc(0.5rem+var(--safe-area-inset-bottom))] tablet:p-4",
            SuspenseBoundary {
                fallback: |_| rsx! {
                    div { class: "flex grow items-center justify-center",
                        NotoEmoji { emoji: Emoji::FlyingSaucer, size: 200 }
                    }
                },
                Card { title, on_close, {children} }
            }
        }
    }
}

#[component]
pub(crate) fn NotFound(segments: Vec<String>) -> Element {
    rsx! {
        GoHome {}
    }
}

fn tool_key(slug: &str) -> Option<ToolKey> {
    TOOLS
        .iter()
        .map(|tool| tool.key)
        .find(|key| key.as_str() == slug)
}

/// A push, not a replace: React's `<Navigate>` pushes, so Back from home
/// returns to the URL that redirects.
#[component]
fn GoHome() -> Element {
    let navigator = use_navigator();
    use_effect(move || {
        navigator.push(Route::Home {});
    });
    rsx! {}
}

#[cfg(test)]
mod tests {
    use dioxus::history::History;

    use crate::history::mount::visit;

    /// `typescript-playground`, the last Tool in the port order (ADR-0038),
    /// is a registry Tool that is not ported; `nope` is no Tool.
    #[test]
    fn a_url_with_nothing_to_show_goes_home() {
        for url in [
            "/about",
            "/tools",
            "/tools/nope",
            "/tools/typescript-playground",
        ] {
            assert_eq!(visit(url).current_route(), "/", "{url}");
        }
    }

    /// As React's `<Navigate>` does, so Back returns to the URL that redirects.
    #[test]
    fn the_redirect_pushes_a_history_entry() {
        let browser = visit("/tools/nope");
        browser.go_back();
        assert_eq!(browser.current_route(), "/tools/nope");
    }

    #[test]
    fn home_stays_where_it_is() {
        assert_eq!(visit("/?x=1").current_route(), "/?x=1");
    }
}

#[cfg(test)]
mod page_card_tests {
    use std::cell::{Cell, RefCell};
    use std::rc::Rc;

    use dioxus::prelude::*;
    use ui::frame::presentation::{ToolPresentation, use_tool_presentation};

    use super::PageCard;
    use crate::test_dom::click::click;
    use crate::test_dom::{Dom, ROOT};

    /// Whether the Tool saw the page presentation.
    #[derive(Clone, Default)]
    struct SawPage(Rc<Cell<bool>>);

    #[component]
    fn LoadedTool() -> Element {
        let saw = use_context::<SawPage>();
        let presentation = use_tool_presentation();
        saw.0
            .set(matches!(presentation, ToolPresentation::Page { .. }));
        rsx! { "the tool" }
    }

    /// A Tool whose module never arrives.
    #[component]
    fn LoadingTool() -> Element {
        let module = use_resource(std::future::pending::<()>);
        module.suspend()?;
        rsx! { "the tool" }
    }

    fn render(app: fn() -> Element) -> (Dom, SawPage) {
        let saw = SawPage::default();
        let mut vdom = VirtualDom::new(app).with_root_context(saw.clone());
        let mut dom = Dom::new();
        vdom.rebuild(&mut dom);
        for _ in 0..3 {
            vdom.render_immediate(&mut dom);
        }
        (dom, saw)
    }

    #[test]
    fn the_tool_shows_in_a_card_headed_by_its_name_and_sees_the_page() {
        let (dom, saw) = render(|| {
            rsx! {
                PageCard { title: "URL Parser", on_close: move |()| {}, LoadedTool {} }
            }
        });
        assert_eq!(dom.count_text(ROOT, "URL Parser"), 1);
        assert_eq!(dom.count_text(ROOT, "the tool"), 1);
        // The card's close dot, named as on `main`.
        assert_eq!(dom.count_text(ROOT, "Close"), 1);
        assert!(saw.0.get());
        assert_eq!(dom.find(ROOT, "img"), None);
    }

    /// As React's `Suspense` on `main`: the flying saucer instead of the card.
    #[test]
    fn a_tool_still_loading_shows_the_flying_saucer_in_place_of_the_card() {
        let (dom, _) = render(|| {
            rsx! {
                PageCard { title: "URL Parser", on_close: move |()| {}, LoadingTool {} }
            }
        });
        assert_eq!(dom.count_text(ROOT, "URL Parser"), 0);
        let saucer = dom.find(ROOT, "img").unwrap();
        assert_eq!(
            dom.attribute(saucer, "src"),
            Some("https://fonts.gstatic.com/s/e/notoemoji/latest/1f6f8/512.gif")
        );
    }

    /// Registers a reset as a Tool's frame does, which logs its runs.
    #[component]
    fn ResettingTool() -> Element {
        let log = use_context::<Log>();
        let presentation = use_tool_presentation();
        use_effect(move || {
            if let ToolPresentation::Page { register_reset } = presentation {
                let log = log.clone();
                register_reset.call(Some(EventHandler::new(move |()| {
                    log.0.borrow_mut().push("reset");
                })));
            }
        });
        rsx! { "the tool" }
    }

    /// What ran, in order.
    #[derive(Clone, Default)]
    struct Log(Rc<RefCell<Vec<&'static str>>>);

    /// As on `main`, closing runs the Tool's reset and then leaves.
    #[test]
    fn the_close_dot_runs_the_registered_reset_then_closes() {
        let log = Log::default();
        let mut vdom = VirtualDom::new(|| {
            let log = use_context::<Log>();
            rsx! {
                PageCard {
                    title: "URL Parser",
                    on_close: move |()| log.0.borrow_mut().push("close"),
                    ResettingTool {}
                }
            }
        })
        .with_root_context(log.clone());
        let mut dom = Dom::new();
        vdom.rebuild(&mut dom);
        for _ in 0..3 {
            vdom.render_immediate(&mut dom);
        }
        assert!(log.0.borrow().is_empty());
        let close = dom.button(ROOT, "Close").unwrap();
        click(&vdom, &dom, close);
        vdom.render_immediate(&mut dom);
        assert_eq!(*log.0.borrow(), ["reset", "close"]);
    }
}

#[cfg(test)]
mod page_boundary_tests {
    use std::cell::{Cell, RefCell};
    use std::future::poll_fn;
    use std::rc::Rc;
    use std::task::{Poll, Waker};

    use dioxus::core::CapturedError;
    use dioxus::prelude::*;
    use registry::ToolKey;

    use super::{PageBoundary, PageCard};
    use crate::test_dom::{Dom, ROOT};

    /// The Tool the page shows; the test changes it between renders.
    #[derive(Clone)]
    struct Showing(Rc<Cell<ToolKey>>);

    /// The hash generator fails to load; any other Tool loads.
    #[component]
    fn Part(tool: ToolKey) -> Element {
        if tool == ToolKey::HashGenerator {
            Err(CapturedError::from_display(
                "Failed to load wasm-split module",
            ))?;
        }
        rsx! { "the tool" }
    }

    /// As on `main`, where the router resets its error boundary on every
    /// navigation: going straight from a crashed Tool's page to another
    /// Tool's shows the other Tool, not the first one's crash.
    #[test]
    fn another_tools_page_clears_the_crash() {
        let showing = Showing(Rc::new(Cell::new(ToolKey::HashGenerator)));
        let mut vdom = VirtualDom::new(|| {
            let tool = use_context::<Showing>().0.get();
            rsx! {
                PageBoundary { tool,
                    Part { tool }
                }
            }
        })
        .with_root_context(showing.clone());
        let mut dom = Dom::new();
        vdom.rebuild(&mut dom);
        for _ in 0..3 {
            vdom.render_immediate(&mut dom);
        }
        assert_eq!(dom.count_text(ROOT, "Something went wrong!"), 1);

        showing.0.set(ToolKey::UuidGenerator);
        vdom.mark_dirty(ScopeId::APP);
        for _ in 0..3 {
            vdom.render_immediate(&mut dom);
        }
        assert_eq!(dom.count_text(ROOT, "Something went wrong!"), 0);
        assert_eq!(dom.count_text(ROOT, "the tool"), 1);
    }

    /// A module download the test fails once the page has started loading it.
    #[derive(Clone, Default)]
    struct Download(Rc<(Cell<bool>, RefCell<Option<Waker>>)>);

    impl Download {
        fn fail(&self) {
            self.0.0.set(true);
            if let Some(waker) = self.0.1.borrow_mut().take() {
                waker.wake();
            }
        }

        /// Whether the module loaded: pending until [`Download::fail`].
        async fn loaded(self) -> bool {
            poll_fn(|context| {
                if self.0.0.get() {
                    Poll::Ready(false)
                } else {
                    *self.0.1.borrow_mut() = Some(context.waker().clone());
                    Poll::Pending
                }
            })
            .await
        }
    }

    /// `ui`'s `LazyTool`, over a download the test controls: it suspends
    /// until the download answers, and a failed one is an error.
    #[component]
    fn LazyPart() -> Element {
        let download = use_context::<Download>();
        let loaded = use_resource(move || download.clone().loaded());
        if !loaded.suspend()?() {
            Err(CapturedError::from_display(
                "Failed to load wasm-split module",
            ))?;
        }
        rsx! { "the tool" }
    }

    /// A download that fails after the page has shown the flying saucer
    /// replaces the saucer with the crash, as the rejected `lazy()` import
    /// does under React's `Suspense` on `main`.
    #[test]
    fn a_download_that_fails_while_loading_shows_the_crash_not_the_saucer() {
        let download = Download::default();
        let mut vdom = VirtualDom::new(|| {
            rsx! {
                PageBoundary { tool: ToolKey::UrlParser,
                    PageCard { title: "URL Parser", on_close: move |()| {}, LazyPart {} }
                }
            }
        })
        .with_root_context(download.clone());
        let mut dom = Dom::new();
        vdom.rebuild(&mut dom);
        for _ in 0..3 {
            vdom.render_immediate(&mut dom);
        }
        assert!(dom.find(ROOT, "img").is_some());
        assert_eq!(dom.count_text(ROOT, "Something went wrong!"), 0);

        download.fail();
        for _ in 0..3 {
            vdom.render_immediate(&mut dom);
        }
        assert_eq!(dom.find(ROOT, "img"), None);
        assert_eq!(dom.count_text(ROOT, "Something went wrong!"), 1);
    }
}
