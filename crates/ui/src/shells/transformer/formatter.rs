//! What CSS Formatter, HTML Formatter and JavaScript Minifier share, `main`'s
//! `renderControls` with a Mode select (Beautify, Minify) and an Indent select
//! (2 spaces, 4 spaces, Tab) that shows only while the mode is Beautify, over
//! a code source and a `text` output. A Tool names the mode it opens in and
//! its `compute`, which reads [`Format`]; the shell saves
//! `{ source, mode, indent }`, as `main` does.

use std::marker::PhantomData;

use registry::StorageKey;
use serde::de::{Deserializer, Error};
use serde::{Deserialize, Serialize, Serializer};

use super::saved::Stored;
use super::selects::{Picks, RowSelect, Selects};
use super::tool::TransformerSelectsShellProps;
use crate::entry::{ToolView, Transformer};
use crate::shells::codec::SelectChoice;

const BEAUTIFY: SelectChoice = SelectChoice {
    value: "beautify",
    label: "Beautify",
};
const MINIFY: SelectChoice = SelectChoice {
    value: "minify",
    label: "Minify",
};
const INDENTS: [SelectChoice; 3] = [
    SelectChoice {
        value: "2",
        label: "2 spaces",
    },
    SelectChoice {
        value: "4",
        label: "4 spaces",
    },
    SelectChoice {
        value: "tab",
        label: "Tab",
    },
];

/// What the Mode and Indent selects chose, as a Tool's `compute` reads it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    /// Indented by `width` spaces, or by one tab each if `tabs`.
    Beautify {
        width: u32,
        tabs: bool,
    },
    Minify,
}

impl Format {
    /// What the string a `compute` is handed holds. An indent that is none of
    /// the options is two spaces.
    pub fn of(chosen: &str) -> Self {
        let picks = Picks::of(chosen);
        let (mode, indent) = (picks.value(0), picks.value(1));
        if mode == MINIFY.value {
            return Self::Minify;
        }
        match indent {
            "4" => Self::Beautify {
                width: 4,
                tabs: false,
            },
            "tab" => Self::Beautify {
                width: 2,
                tabs: true,
            },
            _ => Self::Beautify {
                width: 2,
                tabs: false,
            },
        }
    }
}

/// The mode a Tool opens in, which its Mode select lists first.
pub trait Opens: 'static {
    /// The mode picked when the Tool opens.
    const MODE: Mode;
    /// The Mode select, then the Indent select that shows while it is Beautify.
    const SELECTS: &'static [RowSelect];
}

/// Opens in Beautify, which the select lists first (CSS, HTML).
pub struct BeautifyFirst;

/// Opens in Minify, which the select lists first (JavaScript).
pub struct MinifyFirst;

const INDENT: RowSelect = RowSelect {
    label: "Indent",
    options: &INDENTS,
    initial: "2",
    only_while: Some((0, BEAUTIFY.value)),
};

impl Opens for BeautifyFirst {
    const MODE: Mode = Mode::Beautify;
    const SELECTS: &'static [RowSelect] = &[
        RowSelect {
            label: "Mode",
            options: &[BEAUTIFY, MINIFY],
            initial: BEAUTIFY.value,
            only_while: None,
        },
        INDENT,
    ];
}

impl Opens for MinifyFirst {
    const MODE: Mode = Mode::Minify;
    const SELECTS: &'static [RowSelect] = &[
        RowSelect {
            label: "Mode",
            options: &[MINIFY, BEAUTIFY],
            initial: MINIFY.value,
            only_while: None,
        },
        INDENT,
    ];
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    Beautify,
    Minify,
}

impl Mode {
    fn key(self) -> &'static str {
        match self {
            Self::Beautify => BEAUTIFY.value,
            Self::Minify => MINIFY.value,
        }
    }

    fn from_key(key: &str) -> Option<Self> {
        [Self::Beautify, Self::Minify]
            .into_iter()
            .find(|mode| mode.key() == key)
    }
}

/// `main`'s `indent`: `2` or `4`, or `"tab"`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Indent {
    #[default]
    Two,
    Four,
    Tab,
}

impl Indent {
    fn key(self) -> &'static str {
        match self {
            Self::Two => INDENTS[0].value,
            Self::Four => INDENTS[1].value,
            Self::Tab => INDENTS[2].value,
        }
    }

    fn from_key(key: &str) -> Option<Self> {
        [Self::Two, Self::Four, Self::Tab]
            .into_iter()
            .find(|indent| indent.key() == key)
    }
}

impl Serialize for Indent {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Two => serializer.serialize_u8(2),
            Self::Four => serializer.serialize_u8(4),
            Self::Tab => serializer.serialize_str("tab"),
        }
    }
}

impl<'de> Deserialize<'de> for Indent {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Raw {
            Width(u8),
            Text(String),
        }
        match Raw::deserialize(deserializer)? {
            Raw::Width(2) => Ok(Self::Two),
            Raw::Width(4) => Ok(Self::Four),
            Raw::Text(text) if text == "tab" => Ok(Self::Tab),
            _ => Err(D::Error::custom("not 2, 4 or \"tab\"")),
        }
    }
}

/// What the Tool saves: `main`'s `{ source, mode, indent }`. A mode or an
/// indent that is none of the options takes the default (strict by type).
#[derive(Deserialize, Serialize)]
#[serde(bound = "")]
struct Fields<O: Opens> {
    source: String,
    mode: Mode,
    indent: Indent,
    #[serde(skip)]
    opens: PhantomData<O>,
}

impl<O: Opens> Default for Fields<O> {
    fn default() -> Self {
        Self {
            source: String::new(),
            mode: O::MODE,
            indent: Indent::default(),
            opens: PhantomData,
        }
    }
}

impl<O: Opens> Stored for Fields<O> {
    fn restored(self) -> (String, Option<String>) {
        (
            self.source,
            Some(Picks::encode(&[self.mode.key(), self.indent.key()])),
        )
    }

    fn of(source: &str, chosen: &str) -> Self {
        let picks = Picks::of(chosen);
        Self {
            source: source.to_owned(),
            mode: Mode::from_key(picks.value(0)).unwrap_or(O::MODE),
            indent: Indent::from_key(picks.value(1)).unwrap_or_default(),
            opens: PhantomData,
        }
    }
}

/// What a formatter Tool hands its shell: the props of a `text` output, and a
/// `compute` of the source and what the selects chose, which [`Format::of`]
/// reads.
pub struct TransformerFormatterShellProps {
    pub title: String,
    pub description: Option<String>,
    /// The tile's button that opens the Tool.
    pub trigger_label: &'static str,
    pub source_label: String,
    /// A sample input.
    pub source_placeholder: String,
    /// Names the output, and its Copy button.
    pub result_label: &'static str,
    pub result_placeholder: String,
    /// A note beside the selects, from the source and the output.
    pub note: Option<fn(&str, &str) -> String>,
    pub compute: fn(&str, &str) -> Result<String, String>,
}

impl ToolView<Transformer> {
    /// A formatter Tool's view: a code source, a Mode select and an Indent
    /// select, and a `text` output. `O` is the mode it opens in.
    pub fn transformer_code_formatter_saved<O: Opens>(
        tool: TransformerFormatterShellProps,
        storage_key: StorageKey,
    ) -> Self {
        let TransformerFormatterShellProps {
            title,
            description,
            trigger_label,
            source_label,
            source_placeholder,
            result_label,
            result_placeholder,
            note,
            compute,
        } = tool;
        let props = TransformerSelectsShellProps {
            title,
            description,
            trigger_label,
            source_label,
            source_placeholder,
            result_label,
            result_placeholder,
            selects: Selects {
                selects: O::SELECTS,
                note,
            },
            compute,
        };
        Self::transformer_code_selects_saved::<Fields<O>>(props, storage_key)
    }
}

#[cfg(test)]
mod tests;
