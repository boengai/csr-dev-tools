//! What each route renders. A URL with nothing to show goes home, as on React:
//! an unknown path, an unknown key, and a Tool that is not ported.

use dioxus::prelude::*;
use registry::{TOOLS, ToolKey};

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

/// Sits above the Tool's view, so the head changes without waiting for the
/// Tool (issue 26).
#[component]
fn ToolPage(tool: ToolKey, children: Element) -> Element {
    use_effect(use_reactive!(|tool| apply(&tool_head(tool.tool()))));
    rsx! {
        {children}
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

    /// `url-parser` is a registry Tool that is not ported; `nope` is no Tool.
    #[test]
    fn a_url_with_nothing_to_show_goes_home() {
        for url in ["/about", "/tools", "/tools/nope", "/tools/url-parser"] {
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
