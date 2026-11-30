//! The `CodeMirror` bridge (`js/src/codemirror.ts`): the editor React's code
//! field draws. It edits plain text; the bundle with JSON and SQL is a bridge
//! of its own (#247).
//!
//! [`mount`] draws an editor into an element of the page, and the [`Editor`]
//! it returns removes it when dropped. The caller draws what is around the
//! editor: the disabled styling and the test id.
//!
//! The bridge's theme reads these variables of `src/index.css`. Keep this list:
//! Tailwind writes a variable into the Dioxus stylesheet only when a file it
//! scans names it, and it scans no TypeScript. A test below checks the result.
//! `var(--color-gray-200)`, `var(--color-gray-300)`, `var(--color-gray-400)`,
//! `var(--color-gray-500)`, `var(--color-gray-600)`, `var(--color-gray-700)`,
//! `var(--color-gray-800)`, `var(--color-gray-950)`, `var(--color-info)`,
//! `var(--color-primary)`, `var(--color-primary-light)`,
//! `var(--color-success)`, `var(--color-warning)`, `var(--radius-sm)`.

#[cfg(target_arch = "wasm32")]
mod browser;

use crate::BridgeError;

/// How large the editor's text is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Size {
    #[default]
    Default,
    Compact,
}

/// What an editor shows and how its textbox is named.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Options {
    /// The document it opens with.
    pub doc: String,
    /// Shown while the document is empty.
    pub placeholder: Option<String>,
    /// The textbox's id, which a `<label for>` names.
    pub id: Option<String>,
    pub aria_label: Option<String>,
    pub aria_labelledby: Option<String>,
    pub size: Size,
    /// A disabled editor takes no typing.
    pub disabled: bool,
    /// The editor's height, as a CSS length.
    pub height: Option<String>,
    /// The editor's least height, as a CSS length.
    pub min_height: Option<String>,
}

/// One entry of the options object the bridge reads.
#[cfg(any(test, target_arch = "wasm32"))]
#[derive(Debug, PartialEq, Eq)]
enum Entry<'a> {
    Text(&'a str),
    Flag(bool),
}

#[cfg(any(test, target_arch = "wasm32"))]
impl Options {
    /// What may change on a mounted editor: the `Changes` that `update` in
    /// `js/src/codemirror.ts` reads.
    fn changes(&self) -> Vec<(&'static str, Entry<'_>)> {
        vec![("disabled", Entry::Flag(self.disabled))]
    }

    /// The options under the names `js/src/codemirror.ts` reads. An option
    /// that is not set has no entry.
    fn entries(&self) -> Vec<(&'static str, Entry<'_>)> {
        let mut entries = vec![
            ("doc", Entry::Text(&self.doc)),
            ("compact", Entry::Flag(self.size == Size::Compact)),
        ];
        entries.extend(self.changes());
        let optional = [
            ("placeholder", &self.placeholder),
            ("id", &self.id),
            ("ariaLabel", &self.aria_label),
            ("ariaLabelledBy", &self.aria_labelledby),
            ("height", &self.height),
            ("minHeight", &self.min_height),
        ];
        entries.extend(
            optional
                .into_iter()
                .filter_map(|(name, value)| Some((name, Entry::Text(value.as_deref()?)))),
        );
        entries
    }
}

/// A mounted editor. Dropping it destroys the editor and takes it off the page.
#[must_use = "dropping an Editor removes it from the page at once"]
pub struct Editor {
    #[cfg(target_arch = "wasm32")]
    mounted: browser::Mounted,
    /// No editor is ever made on the host.
    #[cfg(not(target_arch = "wasm32"))]
    never: std::convert::Infallible,
}

/// Loads the bridge at `url` and mounts an editor inside the element whose id
/// is `parent_id`. `on_change` hears the whole document after each edit made
/// in the editor, and nothing after [`Editor::set_value`].
///
/// The element is looked up after the load, so dropping this future before it
/// ends mounts nothing.
///
/// # Errors
///
/// [`BridgeError::Load`] if the bridge did not load, and
/// [`BridgeError::Engine`] if it threw, as it does when the page has no
/// element with that id.
#[cfg_attr(
    not(target_arch = "wasm32"),
    expect(
        clippy::unused_async,
        reason = "the host has no browser to wait on, and the signature is the same on both targets"
    )
)]
pub async fn mount(
    url: &str,
    parent_id: &str,
    options: &Options,
    on_change: impl FnMut(String) + 'static,
) -> Result<Editor, BridgeError> {
    #[cfg(target_arch = "wasm32")]
    {
        let mounted = browser::Mounted::new(url, parent_id, options, on_change).await?;
        Ok(Editor { mounted })
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (url, parent_id, options, on_change);
        Err(BridgeError::Load(
            "no browser to load a bridge in".to_owned(),
        ))
    }
}

impl Editor {
    /// Applies what may change on a mounted editor: `disabled`. The other
    /// options hold from [`mount`] on. As in React, a change of `disabled`
    /// closes an open search panel.
    ///
    /// # Errors
    ///
    /// [`BridgeError::Engine`] if the editor threw.
    pub fn update(&self, options: &Options) -> Result<(), BridgeError> {
        #[cfg(target_arch = "wasm32")]
        {
            self.mounted.update(options)
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = options;
            match self.never {}
        }
    }

    /// Replaces the document, unless it is the one shown. `on_change` hears
    /// nothing of it.
    ///
    /// # Errors
    ///
    /// [`BridgeError::Engine`] if the editor threw.
    pub fn set_value(&self, doc: &str) -> Result<(), BridgeError> {
        #[cfg(target_arch = "wasm32")]
        {
            self.mounted.set_value(doc)
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = doc;
            match self.never {}
        }
    }

    /// Destroys the editor and takes it off the page, as dropping it does.
    pub fn destroy(self) {}
}

#[cfg(test)]
mod tests {
    use std::future::Future;
    use std::pin::pin;
    use std::task::{Context, Poll, Waker};

    use super::*;

    /// The host never waits on a browser, so one poll finishes the call.
    fn now<T>(call: impl Future<Output = T>) -> Option<T> {
        match pin!(call).poll(&mut Context::from_waker(Waker::noop())) {
            Poll::Ready(value) => Some(value),
            Poll::Pending => None,
        }
    }

    #[test]
    fn without_a_browser_the_bridge_does_not_load() {
        let options = Options::default();
        let mounted = now(mount("/bridge.js", "parent", &options, |_| {}));
        assert_eq!(
            mounted.map(Result::err),
            Some(Some(BridgeError::Load(
                "no browser to load a bridge in".to_owned()
            )))
        );
    }

    #[test]
    fn only_the_options_that_are_set_reach_the_bridge() {
        let options = Options {
            doc: "{}".to_owned(),
            ..Options::default()
        };
        assert_eq!(
            options.entries(),
            vec![
                ("doc", Entry::Text("{}")),
                ("compact", Entry::Flag(false)),
                ("disabled", Entry::Flag(false)),
            ]
        );
    }

    /// The names `Options` in `js/src/codemirror.ts` declares.
    #[test]
    fn each_option_takes_the_name_the_bridge_reads() {
        let options = Options {
            doc: "a".to_owned(),
            placeholder: Some("b".to_owned()),
            id: Some("c".to_owned()),
            aria_label: Some("d".to_owned()),
            aria_labelledby: Some("e".to_owned()),
            size: Size::Compact,
            disabled: true,
            height: Some("192px".to_owned()),
            min_height: Some("96px".to_owned()),
        };
        assert_eq!(
            options.entries(),
            vec![
                ("doc", Entry::Text("a")),
                ("compact", Entry::Flag(true)),
                ("disabled", Entry::Flag(true)),
                ("placeholder", Entry::Text("b")),
                ("id", Entry::Text("c")),
                ("ariaLabel", Entry::Text("d")),
                ("ariaLabelledBy", Entry::Text("e")),
                ("height", Entry::Text("192px")),
                ("minHeight", Entry::Text("96px")),
            ]
        );
    }

    /// `doc` may be large, and the bridge's `update` does not read it.
    #[test]
    fn an_update_sends_only_what_may_change() {
        let options = Options {
            doc: "a long document".to_owned(),
            placeholder: Some("b".to_owned()),
            disabled: true,
            ..Options::default()
        };
        assert_eq!(options.changes(), vec![("disabled", Entry::Flag(true))]);
    }

    /// A variable the editor's theme reads and the stylesheet lacks would
    /// leave that rule without a value: no border, or no caret colour.
    #[test]
    fn the_stylesheet_defines_each_variable_the_editor_s_theme_reads() {
        let theme = include_str!("../js/src/codemirror-theme.ts");
        let stylesheet = include_str!("../../ui/assets/stylesheet.css");
        let read: Vec<&str> = theme
            .split("var(")
            .skip(1)
            .filter_map(|after| after.split_once(')').map(|(name, _)| name))
            .collect();
        assert!(!read.is_empty(), "the theme file reads no variable");
        let missing: Vec<&&str> = read
            .iter()
            .filter(|name| !stylesheet.contains(&format!("{name}:")))
            .collect();
        assert!(missing.is_empty(), "{missing:?}");
    }
}
