//! What `mount` takes and hands back: the theme, the options, the URLs, the markers.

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
    pub(super) fn name(self) -> &'static str {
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
    pub(super) fn from_code(code: u32) -> Self {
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
pub(super) enum Entry<'a> {
    Text(&'a str),
}

#[cfg(any(test, target_arch = "wasm32"))]
impl Urls<'_> {
    /// The URLs under the names `Urls` in `js/src/monaco.ts` declares.
    pub(super) fn entries(&self) -> Vec<(&'static str, Entry<'_>)> {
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
    pub(super) fn entries(&self) -> Vec<(&'static str, Entry<'_>)> {
        vec![
            ("doc", Entry::Text(self.doc)),
            ("jsParentId", Entry::Text(self.js_parent_id)),
            ("theme", Entry::Text(self.theme.name())),
            ("tsParentId", Entry::Text(self.ts_parent_id)),
        ]
    }
}
