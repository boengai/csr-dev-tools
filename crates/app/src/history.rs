//! The history the router reads: the browser's, shown as the path alone.
//!
//! When it mounts, dioxus-router replaces the URL with its own spelling of the
//! route if that differs from what it read, and writes the path alone. A route
//! cannot spell a query back as it arrived (the derive writes a `?` even for an
//! empty one, and decodes `%26` into `&`), so the router never sees the query
//! or the fragment. The path takes the router's spelling before the router
//! mounts, so it has nothing to replace, and the browser keeps both.

use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use dioxus::history::History;

use crate::route::Route;

pub(crate) struct PathHistory(Rc<dyn History>, Arrival);

/// How the app came to the page it shows.
#[derive(Clone, Debug, Default)]
pub(crate) struct Arrival(Arc<AtomicBool>);

impl Arrival {
    /// Whether the browser's Back or Forward brought it, rather than a link or
    /// the first load.
    pub(crate) fn by_pop(&self) -> bool {
        self.0.load(Ordering::Relaxed)
    }

    fn set(&self, by_pop: bool) {
        self.0.store(by_pop, Ordering::Relaxed);
    }

    /// For a test that stands in for the browser's Back.
    #[cfg(test)]
    pub(crate) fn set_for_test(&self, by_pop: bool) {
        self.set(by_pop);
    }
}

/// A URL's path, and its query and fragment.
fn split_path(url: &str) -> (&str, &str) {
    let end = url.find(['?', '#']).unwrap_or(url.len());
    url.split_at(end)
}

fn without_trailing_slash(path: &str) -> &str {
    match path.strip_suffix('/') {
        Some(trimmed) if !trimmed.is_empty() => trimmed,
        _ => path,
    }
}

/// The path as the router writes its route: `%75` becomes `u`, for one.
/// Spelled until it stops changing: the router reads its own spelling again
/// and would rewrite once more, so `%2575` must end as `u`, not `%75`.
fn router_spelling(path: &str) -> String {
    let mut spelled = path.to_owned();
    // A path shrinks or stays as it is each round; the bound only guards
    // against a spelling that never settles.
    for _ in 0..8 {
        let next = spelled
            .parse::<Route>()
            .map_or_else(|_| spelled.clone(), |route| route.to_string());
        if next == spelled {
            break;
        }
        spelled = next;
    }
    spelled
}

impl PathHistory {
    /// Wraps the browser's history, after dropping the URL's trailing slash
    /// as React does, and spelling its path as the router will.
    pub(crate) fn new(browser: Rc<dyn History>) -> Self {
        let url = browser.current_route();
        let (path, rest) = split_path(&url);
        let trimmed = without_trailing_slash(path);
        let spelled = router_spelling(trimmed);
        // A path the router does not know keeps its own escapes in the URL:
        // spelled, `%2F..` would become a real `/..`, which the browser
        // resolves away, so Back could not return to it. The router reads the
        // spelled path through `current_route` either way.
        let shown = if matches!(spelled.parse::<Route>(), Ok(Route::NotFound { .. })) {
            trimmed
        } else {
            spelled.as_str()
        };
        if shown != path {
            browser.replace(format!("{shown}{rest}"));
        }
        Self(browser, Arrival::default())
    }

    /// For the app to read, as it changes.
    pub(crate) fn arrival(&self) -> Arrival {
        self.1.clone()
    }
}

impl History for PathHistory {
    fn current_route(&self) -> String {
        let url = self.0.current_route();
        router_spelling(without_trailing_slash(split_path(&url).0))
    }

    // Every other method, defaulted ones included, is the browser's.
    fn current_prefix(&self) -> Option<String> {
        self.0.current_prefix()
    }

    fn can_go_back(&self) -> bool {
        self.0.can_go_back()
    }

    fn go_back(&self) {
        self.0.go_back();
    }

    fn can_go_forward(&self) -> bool {
        self.0.can_go_forward()
    }

    fn go_forward(&self) {
        self.0.go_forward();
    }

    fn push(&self, route: String) {
        self.1.set(false);
        self.0.push(route);
    }

    fn replace(&self, path: String) {
        self.0.replace(path);
    }

    fn external(&self, url: String) -> bool {
        self.0.external(url)
    }

    // The browser calls this for Back and Forward, never for a push.
    fn updater(&self, callback: Arc<dyn Fn() + Send + Sync>) {
        let arrival = self.1.clone();
        self.0.updater(Arc::new(move || {
            arrival.set(true);
            callback();
        }));
    }

    fn include_prevent_default(&self) -> bool {
        self.0.include_prevent_default()
    }
}

#[cfg(test)]
mod arrival_tests;

#[cfg(test)]
pub(crate) mod mount {
    use std::rc::Rc;

    use dioxus::core::NoOpMutations;
    use dioxus::history::MemoryHistory;
    use dioxus::prelude::*;
    use ui::app::{Dashboard, Settings};

    use super::*;
    use crate::head::Metas;

    /// The browser's history once the router has mounted at `url` and run its
    /// effects.
    pub(crate) fn visit(url: &str) -> Rc<MemoryHistory> {
        let browser = Rc::new(MemoryHistory::with_initial_path(url));
        let history: Rc<dyn History> = Rc::new(PathHistory::new(browser.clone()));
        let mut dom = VirtualDom::new(|| {
            use_context_provider(Dashboard::unopened);
            use_context_provider(Settings::unread);
            rsx! {
                Router::<Route> {}
            }
        })
        .with_root_context(history)
        .with_root_context(Metas::default());
        dom.rebuild_in_place();
        for _ in 0..3 {
            dom.render_immediate(&mut NoOpMutations);
        }
        browser
    }
}

#[cfg(test)]
mod tests {
    use std::rc::Rc;

    use dioxus::history::MemoryHistory;

    use super::mount::visit;
    use super::*;

    /// The router rewrites the URL to its own spelling of the route when that
    /// differs from what it read, which would drop a query such as the
    /// `?mode=` React's codec shell reads.
    #[test]
    fn mounting_the_router_keeps_the_query_and_fragment() {
        for url in ["/", "/?utm_source=x#top", "/?q=a%26b"] {
            assert_eq!(visit(url).current_route(), url);
        }
    }

    /// It also rewrites a path it would spell differently, such as one with a
    /// needless escape. This Tool is not ported, so the router goes home: Back
    /// shows what became of the entry.
    #[test]
    fn a_path_the_router_spells_differently_keeps_the_query_and_fragment() {
        let browser = visit("/tools/%75rl-parser/?q=a%26b#top");
        browser.go_back();
        assert_eq!(browser.current_route(), "/tools/url-parser?q=a%26b#top");
    }

    /// A doubly escaped path is spelled until the router would not rewrite it
    /// again, so its query and fragment survive the second rewrite too.
    #[test]
    fn a_doubly_escaped_path_keeps_the_query_and_fragment() {
        let browser = visit("/tools/%2575rl-parser?q=a%26b#top");
        browser.go_back();
        assert_eq!(browser.current_route(), "/tools/url-parser?q=a%26b#top");
    }

    /// An escaped slash in a path the router does not know stays escaped, so
    /// the browser never resolves a `..` it spells out, and Back returns to it.
    #[test]
    fn an_unknown_path_keeps_its_escapes() {
        let browser = visit("/missing%2F..?q=1#top");
        browser.go_back();
        assert_eq!(browser.current_route(), "/missing%2F..?q=1#top");
    }

    /// As on React, which drops the slash the static host adds to a stamped
    /// page's URL.
    #[test]
    fn a_trailing_slash_leaves_the_url() {
        for (url, shown) in [
            ("/tools/url-parser/", "/tools/url-parser"),
            (
                "/tools/url-parser/?mode=b-to-a&q=a%26b#top",
                "/tools/url-parser?mode=b-to-a&q=a%26b#top",
            ),
            ("/tools/url-parser#a/", "/tools/url-parser#a/"),
        ] {
            let browser = Rc::new(MemoryHistory::with_initial_path(url));
            PathHistory::new(browser.clone());
            assert_eq!(browser.current_route(), shown, "{url}");
        }
    }

    #[test]
    fn the_router_reads_the_path_alone() {
        for (url, path) in [
            ("/", "/"),
            ("/?mode=a", "/"),
            ("/#top", "/"),
            ("/tools/url-parser", "/tools/url-parser"),
            ("/tools/url-parser/?mode=a#b", "/tools/url-parser"),
            ("/tools/url-parser#b?c", "/tools/url-parser"),
        ] {
            let browser = Rc::new(MemoryHistory::with_initial_path(url));
            assert_eq!(PathHistory::new(browser).current_route(), path, "{url}");
        }
    }
}
