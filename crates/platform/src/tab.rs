//! A new tab on one of the app's own Tool pages, as `main`'s DB Diagram opens
//! Mermaid Renderer: `window.open('/tools/<key>', '_blank')`.
//!
//! [`open`] takes a [`ToolRoute`], not a URL, so a Tool cannot send the browser
//! anywhere else.

use crate::Error;

/// A Tool's page, `/tools/<key>`, on the app's own origin.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToolRoute {
    path: String,
}

impl ToolRoute {
    /// The page of the Tool with this key, as `registry`'s `ToolKey::as_str`
    /// spells it. `None` for text that is not spelt as a key is (lowercase
    /// letters, digits and hyphens), so no `/`, `.`, `:`, `?` or `#` reaches
    /// the path. Whether such a Tool exists is not checked: `platform` may not
    /// depend on `registry`.
    pub fn new(key: &'static str) -> Option<Self> {
        let is_key = !key.is_empty()
            && key
                .bytes()
                .all(|byte| matches!(byte, b'a'..=b'z' | b'0'..=b'9' | b'-'));
        is_key.then(|| Self {
            path: format!("/tools/{key}"),
        })
    }

    pub fn path(&self) -> &str {
        &self.path
    }
}

/// What the browser did with [`open`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NewTab {
    Opened,
    /// `window.open` gave back no window: a popup blocker, or a sandbox with
    /// no `allow-popups`. `main` does not look, and shows nothing.
    Blocked,
}

/// Opens `route` in a new tab. A popup blocker lets this through only from the
/// handler of a click or key press, so call it there, before anything is
/// awaited.
///
/// As on `main`, the call passes no `noopener`: the new tab is the app itself,
/// and with `noopener` `window.open` returns no window even when it opened
/// one, so a blocked tab could not be told apart.
///
/// The browser throwing is [`Error::Browser`]; the host is
/// [`Error::Unsupported`].
pub fn open(route: &ToolRoute) -> Result<NewTab, Error> {
    #[cfg(target_arch = "wasm32")]
    {
        let window = crate::globals::window()?
            .open_with_url_and_target(route.path(), "_blank")
            .map_err(Error::thrown("Window.open"))?;
        Ok(match window {
            Some(_) => NewTab::Opened,
            None => NewTab::Blocked,
        })
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = route;
        Err(Error::Unsupported)
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    #[test]
    fn opening_is_unsupported_on_the_host() {
        let route = ToolRoute {
            path: "/tools/mermaid-renderer".to_owned(),
        };
        assert_eq!(open(&route), Err(Error::Unsupported));
    }

    #[test]
    fn a_key_names_its_tool_page() {
        assert_eq!(
            ToolRoute::new("mermaid-renderer")
                .as_ref()
                .map(ToolRoute::path),
            Some("/tools/mermaid-renderer")
        );
        assert_eq!(
            ToolRoute::new("base64-codec").as_ref().map(ToolRoute::path),
            Some("/tools/base64-codec")
        );
    }

    #[test]
    fn text_that_could_leave_the_tool_pages_is_no_route() {
        for text in [
            "",
            ".",
            "..",
            "/",
            "//evil.example",
            "https://evil.example",
            "javascript:alert",
            "a/b",
            "a\\b",
            "%2e%2e",
            "a?b",
            "a#b",
            "a b",
            "a\nb",
            "Mermaid-Renderer",
            "mermaid_renderer",
            "mérmaid",
        ] {
            assert_eq!(ToolRoute::new(text), None, "{text:?}");
        }
    }
}
