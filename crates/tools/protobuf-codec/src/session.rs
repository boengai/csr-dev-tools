//! What the Tool keeps beyond one open dialog, and what it saves: `main`'s
//! `PersistedState`, and the `useState` of its orchestrator.

use dioxus::prelude::*;
use serde::{Deserialize, Serialize};

use crate::codec::Action;

/// What the dialog saves under `csr-dev-tools-protobuf-codec-input`, in the
/// order and under the names `main` writes: the schema, and the source and
/// format of each direction. A format is kept as text, so that one `main`
/// would write, or an older build did, comes back as it was.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub(crate) struct Fields {
    pub(crate) decode_format: String,
    pub(crate) decode_source: String,
    pub(crate) encode_format: String,
    pub(crate) encode_source: String,
    pub(crate) schema: String,
}

impl Default for Fields {
    fn default() -> Self {
        Self {
            decode_format: "base64".to_owned(),
            decode_source: String::new(),
            encode_format: "base64".to_owned(),
            encode_source: String::new(),
            schema: String::new(),
        }
    }
}

impl Fields {
    pub(crate) fn source(&self, action: Action) -> &str {
        match action {
            Action::Encode => &self.encode_source,
            Action::Decode => &self.decode_source,
        }
    }

    pub(crate) fn format(&self, action: Action) -> &str {
        match action {
            Action::Encode => &self.encode_format,
            Action::Decode => &self.decode_format,
        }
    }

    pub(crate) fn with_source(mut self, action: Action, source: String) -> Self {
        match action {
            Action::Encode => self.encode_source = source,
            Action::Decode => self.decode_source = source,
        }
        self
    }

    pub(crate) fn with_format(mut self, action: Action, format: String) -> Self {
        match action {
            Action::Encode => self.encode_format = format,
            Action::Decode => self.decode_format = format,
        }
        self
    }
}

/// The direction the tile's last button asked for. The frame tells the Tool
/// the button before it renders the dialog, whose title and body take it.
pub(crate) static ASKED: GlobalSignal<Action> = Signal::global(Action::default);

/// The message type the visitor picked, which outlives the dialog as `main`'s
/// orchestrator keeps it. It counts only while the schema defines it.
static CHOSEN: GlobalSignal<String> = Signal::global(String::new);

/// A tile button was pressed, by its place in the tile.
pub(crate) fn opened_by(place: usize) {
    *ASKED.write() = if place == 1 {
        Action::Decode
    } else {
        Action::Encode
    };
}

pub(crate) fn asked() -> Action {
    *ASKED.read()
}

pub(crate) fn chosen() -> String {
    CHOSEN.read().clone()
}

pub(crate) fn choose(message_type: String) {
    *CHOSEN.write() = message_type;
}

thread_local! {
    /// The file read that is wanted, if any: the number of the last one started
    /// or ended. It is not the body's, which is gone when a read ends after the
    /// dialog closes.
    static READ: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

/// Makes every file read under way stale, and returns the number of the one
/// that is wanted from now on: a later upload, typing in the source, and the
/// dialog closing or opening to the other direction all do.
pub(crate) fn supersede_reads() -> u64 {
    READ.with(|read| {
        read.set(read.get().wrapping_add(1));
        read.get()
    })
}

/// Whether read number `ticket` is still the one wanted.
pub(crate) fn is_wanted(ticket: u64) -> bool {
    READ.with(|read| read.get() == ticket)
}
