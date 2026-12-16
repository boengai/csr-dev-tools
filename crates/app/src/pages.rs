//! What each route renders. A URL with nothing to show goes home, as on React:
//! an unknown path, an unknown key, and a Tool that is not ported.

use dioxus::prelude::*;
use registry::{TOOLS, ToolKey};
use ui::components::card::Card;
use ui::components::noto_emoji::{Emoji, NotoEmoji};
use ui::frame::presentation::ToolPresentation;

use crate::crash::Crash;
use crate::head::{apply, tool_head};
use crate::ported_tools::tool_view;
use crate::route::Route;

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
        // The padding keeps the card clear of the home indicator and of a display
        // cutout at the sides, by the larger of the inset and the padding there
        // is, so that a screen with no cutout is as it was. `tablet:p-4` sets all
        // four sides, so each of the three insets has a `tablet:` rule too.
        // The padding keeps the card clear of the home indicator and of a display
        // cutout at the sides, by the larger of the inset and the padding there
        // is, so that a screen with no cutout is as it was. `tablet:p-4` sets all
        // four sides, so each of the three insets has a `tablet:` rule too.
        div { class: "flex min-h-0 grow flex-col p-2 pb-[calc(0.5rem+var(--safe-area-inset-bottom))] pl-[max(0.5rem,env(safe-area-inset-left))] pr-[max(0.5rem,env(safe-area-inset-right))] tablet:p-4 tablet:pb-[calc(1rem+var(--safe-area-inset-bottom))] tablet:pl-[max(1rem,env(safe-area-inset-left))] tablet:pr-[max(1rem,env(safe-area-inset-right))]",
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
    use std::cell::Cell;

    use dioxus::history::History;
    use dioxus::prelude::*;
    use registry::TOOLS;

    use crate::history::mount::visit;
    use crate::ported_tools::tool_view;

    /// The path of a registry Tool that has no view yet, if one is left: the
    /// port order is a soft one, so no Tool is named here, and a port that
    /// lands cannot break this test. A view is made in a running app, so the
    /// search runs in one.
    fn an_unported_tool() -> Option<String> {
        thread_local! {
            static FOUND: Cell<Option<&'static str>> = const { Cell::new(None) };
        }
        fn app() -> Element {
            let left = TOOLS.iter().find(|tool| tool_view(tool.key).is_none());
            FOUND.with(|found| found.set(left.map(|tool| tool.key.as_str())));
            VNode::empty()
        }
        VirtualDom::new(app).rebuild_in_place();
        FOUND.with(Cell::get).map(|key| format!("/tools/{key}"))
    }

    /// `nope` is no Tool, and a registry Tool that is not ported is one with
    /// nothing to show: both go home.
    #[test]
    fn a_url_with_nothing_to_show_goes_home() {
        let mut urls = vec![
            "/about".to_owned(),
            "/tools".to_owned(),
            "/tools/nope".to_owned(),
        ];
        // None once every Tool is ported.
        urls.extend(an_unported_tool());
        for url in urls {
            assert_eq!(visit(&url).current_route(), "/", "{url}");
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

    /// The card reaches the home indicator and both sides of the screen, so its
    /// padding is the larger of the inset and what it had, on a phone and from a
    /// tablet up, where `tablet:p-4` would otherwise set all four sides again.
    #[test]
    fn the_card_keeps_clear_of_a_display_cutout_and_the_home_indicator() {
        let (dom, _) = render(|| {
            rsx! {
                PageCard { title: "URL Parser", on_close: move |()| {}, LoadedTool {} }
            }
        });
        let card = dom.elements(ROOT)[0];
        let classes = dom.attribute(card, "class").expect("its classes");
        for wanted in [
            "pb-[calc(0.5rem+var(--safe-area-inset-bottom))]",
            "pl-[max(0.5rem,env(safe-area-inset-left))]",
            "pr-[max(0.5rem,env(safe-area-inset-right))]",
            "tablet:pb-[calc(1rem+var(--safe-area-inset-bottom))]",
            "tablet:pl-[max(1rem,env(safe-area-inset-left))]",
            "tablet:pr-[max(1rem,env(safe-area-inset-right))]",
        ] {
            assert!(
                classes.split_whitespace().any(|class| class == wanted),
                "no {wanted} in {classes}"
            );
        }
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
    use std::cell::Cell;
    use std::rc::Rc;

    use dioxus::core::CapturedError;
    use dioxus::prelude::*;
    use registry::ToolKey;

    use super::PageBoundary;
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
}
