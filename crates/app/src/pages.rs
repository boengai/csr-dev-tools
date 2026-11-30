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
    // The Tool's frame registers the reset it would run as its dialog closed;
    // the close dot runs it before going home, so closing is still "done".
    let mut reset = use_signal(|| None::<EventHandler<()>>);
    let register_reset = use_callback(move |handler| reset.set(handler));
    let close = move |()| {
        if let Some(reset) = reset() {
            reset.call(());
        }
        navigator.push(Route::Home {});
    };
    // A Tool that fails to load takes the page, as the failed import does on
    // `main`. The boundary goes with the page, and is keyed by the Tool, so
    // leaving for any other page recovers.
    rsx! {
        ErrorBoundary {
            key: "{tool.as_str()}",
            handle_error: |errors| rsx! {
                Crash { errors }
            },
            PageCard {
                title: tool.tool().name,
                register_reset,
                on_close: close,
                {children}
            }
        }
    }
}

/// The card that holds the Tool's name, with the flying saucer in its place
/// until the Tool's module has loaded. The Tool sees the page presentation.
#[component]
pub(crate) fn PageCard(
    title: String,
    register_reset: Callback<Option<EventHandler<()>>>,
    on_close: EventHandler<()>,
    children: Element,
) -> Element {
    use_context_provider(|| ToolPresentation::Page { register_reset });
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
    use std::cell::Cell;
    use std::rc::Rc;

    use dioxus::prelude::*;
    use ui::frame::presentation::{ToolPresentation, use_tool_presentation};

    use super::PageCard;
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
                PageCard {
                    title: "URL Parser",
                    register_reset: move |_| {},
                    on_close: move |()| {},
                    LoadedTool {}
                }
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
                PageCard {
                    title: "URL Parser",
                    register_reset: move |_| {},
                    on_close: move |()| {},
                    LoadingTool {}
                }
            }
        });
        assert_eq!(dom.count_text(ROOT, "URL Parser"), 0);
        let saucer = dom.find(ROOT, "img").unwrap();
        assert_eq!(
            dom.attribute(saucer, "src"),
            Some("https://fonts.gstatic.com/s/e/notoemoji/latest/1f6f8/512.gif")
        );
    }
}
