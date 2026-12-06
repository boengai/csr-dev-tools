//! The Monaco bridge (`js/src/monaco.ts`): the TypeScript Playground's two
//! editors, its compiler options, its markers and its emit, behind one handle
//! (ADR-0033 §2 and §3). It is what React's `TypescriptPlayground` does with
//! `@monaco-editor/react`, and the Tool passes nothing more than the sample code
//! and the theme:
//!
//! - **The editors.** A TypeScript editor with the document, and a read-only
//!   JavaScript editor under it for the emitted code, both with React's options
//!   (automatic layout, 14px text, no minimap, no scrolling past the last line,
//!   two-space tabs). The caller owns two elements, and the bridge puts an editor
//!   in each.
//! - **The compiler options** are React's `beforeMount`, fixed in the bridge,
//!   with `target` `ESNext`. `main` fixed that: `ES2022` is no Monaco target, so
//!   React's output was ES5-style before.
//! - **Markers.** `on_markers` hears every marker of the TypeScript document,
//!   whatever its severity, each time they change, as React's `onValidate` does.
//!   The Tool keeps the errors and warnings.
//! - **Emit.** [`Playground::emit`] is `getEmitOutput` of the TypeScript file. The
//!   Tool debounces it, as React does (500 ms after a change and once at mount),
//!   and shows the result with [`Playground::set_output`].
//!
//! Monaco is self-hosted. Five files make the bridge: the module, its stylesheet
//! (which it links itself, with the codicon font inside as `data:`) and the two
//! workers Monaco starts, an editor worker and a TypeScript worker, each a module
//! worker from its own hashed file. The caller hands over the four URLs,
//! `platform::bridges::MONACO` and `MONACO_STYLESHEET`, `MONACO_EDITOR_WORKER` and
//! `MONACO_TS_WORKER`, and nothing downloads any of them until [`mount`] runs.
//! The workers stop with the last [`Playground`]: dropping it, or [`Playground::destroy`],
//! takes both editors and their models down, and Monaco then stops its two workers.
//!
//! `window.monaco` is set (`globalAPI`), where the e2e reads it: its models are
//! `monaco.editor.getModels()`, the TypeScript one first. Setting its text there
//! reaches `on_change`, as an edit does.

#[cfg(target_arch = "wasm32")]
mod browser;

use crate::BridgeError;

/// The editors' colours. React always passes `vs-dark`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Theme {
    /// Monaco's `vs-dark`.
    #[default]
    Dark,
    /// Monaco's `vs`.
    Light,
}

#[cfg(any(test, target_arch = "wasm32"))]
impl Theme {
    /// The name the bridge reads.
    fn name(self) -> &'static str {
        match self {
            Self::Dark => "dark",
            Self::Light => "light",
        }
    }
}

/// How serious a marker is: Monaco's `MarkerSeverity`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Severity {
    Hint,
    Info,
    Warning,
    Error,
}

#[cfg(any(test, target_arch = "wasm32"))]
impl Severity {
    /// From Monaco's number: 1 hint, 2 info, 4 warning, 8 error. No other
    /// number is a severity, and the least one stands in for it.
    fn from_code(code: u32) -> Self {
        match code {
            8 => Self::Error,
            4 => Self::Warning,
            2 => Self::Info,
            _ => Self::Hint,
        }
    }
}

/// One marker of the TypeScript document. Lines and columns are 1-based, as
/// Monaco's are.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Marker {
    pub column: u32,
    pub end_column: u32,
    pub end_line: u32,
    pub line: u32,
    pub message: String,
    pub severity: Severity,
}

/// Where the bridge's files are: the four `asset!()` URLs of `platform::bridges`
/// other than the module's own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Urls<'a> {
    /// `MONACO_EDITOR_WORKER`.
    pub editor_worker: &'a str,
    /// `MONACO_STYLESHEET`.
    pub stylesheet: &'a str,
    /// `MONACO_TS_WORKER`.
    pub ts_worker: &'a str,
}

/// What the two editors open with, and where they go.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Options<'a> {
    /// The TypeScript editor opens with this.
    pub doc: &'a str,
    /// The id of the element the read-only JavaScript editor goes in.
    pub js_parent_id: &'a str,
    pub theme: Theme,
    /// The id of the element the TypeScript editor goes in.
    pub ts_parent_id: &'a str,
}

/// One entry of the objects the bridge reads.
#[cfg(any(test, target_arch = "wasm32"))]
#[derive(Debug, PartialEq, Eq)]
enum Entry<'a> {
    Text(&'a str),
}

#[cfg(any(test, target_arch = "wasm32"))]
impl Urls<'_> {
    /// The URLs under the names `Urls` in `js/src/monaco.ts` declares.
    fn entries(&self) -> Vec<(&'static str, Entry<'_>)> {
        vec![
            ("editorWorker", Entry::Text(self.editor_worker)),
            ("stylesheet", Entry::Text(self.stylesheet)),
            ("tsWorker", Entry::Text(self.ts_worker)),
        ]
    }
}

#[cfg(any(test, target_arch = "wasm32"))]
impl Options<'_> {
    /// The options under the names `Options` in `js/src/monaco.ts` declares.
    fn entries(&self) -> Vec<(&'static str, Entry<'_>)> {
        vec![
            ("doc", Entry::Text(self.doc)),
            ("jsParentId", Entry::Text(self.js_parent_id)),
            ("theme", Entry::Text(self.theme.name())),
            ("tsParentId", Entry::Text(self.ts_parent_id)),
        ]
    }
}

/// The two mounted editors. Dropping it takes them down, and with the last one
/// Monaco's workers stop.
#[must_use = "dropping a Playground takes both editors down at once"]
pub struct Playground {
    #[cfg(target_arch = "wasm32")]
    mounted: browser::Mounted,
    /// No editor is ever made on the host.
    #[cfg(not(target_arch = "wasm32"))]
    never: std::convert::Infallible,
}

/// Loads the bridge at `url`, links its stylesheet, and mounts both editors, the
/// TypeScript one in the element with `options.ts_parent_id` and the
/// JavaScript one in `options.js_parent_id`. The elements are looked up after
/// the load, so they may be drawn while it runs.
///
/// `on_change` hears each change of the TypeScript document, an edit or a
/// [`Playground::set_value`]. `on_markers` hears all the markers of that
/// document, whatever their severity, after each change of them: an empty list
/// is the errors gone.
///
/// Dropping the future before it ends takes the editors down when they are made,
/// so a navigation mid-load leaves no editor and no worker behind.
///
/// # Errors
///
/// [`BridgeError::Load`] if the bridge did not load, so the next call tries
/// again. [`BridgeError::Engine`] if the stylesheet did not load, or the page has
/// no element with one of the ids.
#[cfg_attr(
    not(target_arch = "wasm32"),
    expect(
        clippy::unused_async,
        reason = "the host has no browser to wait on, and the signature is the same on both targets"
    )
)]
pub async fn mount(
    url: &str,
    urls: &Urls<'_>,
    options: &Options<'_>,
    on_change: impl FnMut() + 'static,
    on_markers: impl FnMut(Vec<Marker>) + 'static,
) -> Result<Playground, BridgeError> {
    #[cfg(target_arch = "wasm32")]
    {
        let mounted = browser::Mounted::new(url, urls, options, on_change, on_markers).await?;
        Ok(Playground { mounted })
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (url, urls, options, on_change, on_markers);
        Err(BridgeError::Load(
            "no browser to load a bridge in".to_owned(),
        ))
    }
}

impl Playground {
    /// The TypeScript document.
    #[must_use]
    pub fn value(&self) -> String {
        #[cfg(target_arch = "wasm32")]
        {
            self.mounted.value()
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            match self.never {}
        }
    }

    /// Replaces the TypeScript document. `on_change` hears it, as it hears an edit.
    ///
    /// # Errors
    ///
    /// [`BridgeError::Engine`] if Monaco threw, as it does for a closed playground.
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

    /// Shows `text` in the read-only JavaScript editor, unless it shows it already.
    ///
    /// # Errors
    ///
    /// [`BridgeError::Engine`] if Monaco threw.
    pub fn set_output(&self, text: &str) -> Result<(), BridgeError> {
        #[cfg(target_arch = "wasm32")]
        {
            self.mounted.set_output(text)
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = text;
            match self.never {}
        }
    }

    /// The JavaScript the TypeScript document emits, as React's `transpile` reads
    /// it: the first output file's text, or an empty string when there is none.
    /// The first call starts Monaco's TypeScript worker, if it is not running.
    ///
    /// # Errors
    ///
    /// [`BridgeError::Engine`] with the worker's message if it failed, or
    /// `The playground is closed` if the playground was dropped during the call.
    #[cfg_attr(
        not(target_arch = "wasm32"),
        expect(
            clippy::unused_async,
            reason = "the host has no browser to wait on, and the signature is the same on both targets"
        )
    )]
    pub async fn emit(&self) -> Result<String, BridgeError> {
        #[cfg(target_arch = "wasm32")]
        {
            self.mounted.emit().await
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            match self.never {}
        }
    }

    /// Changes the editors' colours. Monaco has one theme for the page, so this
    /// changes every editor on it.
    ///
    /// # Errors
    ///
    /// [`BridgeError::Engine`] if Monaco threw.
    pub fn set_theme(&self, theme: Theme) -> Result<(), BridgeError> {
        #[cfg(target_arch = "wasm32")]
        {
            self.mounted.set_theme(theme)
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = theme;
            match self.never {}
        }
    }

    /// Lays both editors out again, for when the size of their elements changed
    /// in a way a resize observer does not see. Both editors lay themselves out
    /// when their elements are resized.
    ///
    /// # Errors
    ///
    /// [`BridgeError::Engine`] if Monaco threw.
    pub fn layout(&self) -> Result<(), BridgeError> {
        #[cfg(target_arch = "wasm32")]
        {
            self.mounted.layout()
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            match self.never {}
        }
    }

    /// Takes both editors and their models down, as dropping it does. With the
    /// last playground, Monaco's two workers stop.
    pub fn destroy(self) {}
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::now;

    fn options() -> Options<'static> {
        Options {
            doc: "const x = 1",
            js_parent_id: "js",
            theme: Theme::Dark,
            ts_parent_id: "ts",
        }
    }

    fn urls() -> Urls<'static> {
        Urls {
            editor_worker: "/e.js",
            stylesheet: "/m.css",
            ts_worker: "/t.js",
        }
    }

    #[test]
    fn without_a_browser_the_bridge_does_not_load() {
        let mounted = now(mount("/bridge.js", &urls(), &options(), || {}, |_| {}));
        assert_eq!(
            mounted.map(Result::err),
            Some(Some(BridgeError::Load(
                "no browser to load a bridge in".to_owned()
            )))
        );
    }

    /// The names `Urls` in `js/src/monaco.ts` declares.
    #[test]
    fn each_url_takes_the_name_the_bridge_reads() {
        assert_eq!(
            urls().entries(),
            vec![
                ("editorWorker", Entry::Text("/e.js")),
                ("stylesheet", Entry::Text("/m.css")),
                ("tsWorker", Entry::Text("/t.js")),
            ]
        );
    }

    /// The names `Options` in `js/src/monaco.ts` declares, and the theme names its
    /// `Theme` type has.
    #[test]
    fn each_option_takes_the_name_the_bridge_reads() {
        let light = Options {
            theme: Theme::Light,
            ..options()
        };
        assert_eq!(
            options().entries(),
            vec![
                ("doc", Entry::Text("const x = 1")),
                ("jsParentId", Entry::Text("js")),
                ("theme", Entry::Text("dark")),
                ("tsParentId", Entry::Text("ts")),
            ]
        );
        assert_eq!(light.entries()[2], ("theme", Entry::Text("light")));
        assert_eq!(Theme::default(), Theme::Dark);
    }

    /// Monaco's `MarkerSeverity`: 1 hint, 2 info, 4 warning, 8 error.
    #[test]
    fn a_marker_s_severity_is_monaco_s_number() {
        assert_eq!(Severity::from_code(1), Severity::Hint);
        assert_eq!(Severity::from_code(2), Severity::Info);
        assert_eq!(Severity::from_code(4), Severity::Warning);
        assert_eq!(Severity::from_code(8), Severity::Error);
        // No other number is one: the least serious stands in.
        assert_eq!(Severity::from_code(0), Severity::Hint);
        assert_eq!(Severity::from_code(3), Severity::Hint);
        assert_eq!(Severity::from_code(16), Severity::Hint);
    }
}
