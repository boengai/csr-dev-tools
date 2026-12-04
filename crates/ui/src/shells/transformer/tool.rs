//! What a Transformer Tool hands its shell, and what the shell takes of it.

use super::choice::{Choice, Single};
use super::controls::ControlSet;
use super::keyed::{KeyField, Keyed};
use super::kind::{Compute, Draw, Fields, Kind, Text};
use super::noted::{self, Notices};
use super::options::{Options, OptionsRow};
use super::pickers::{Pickers, PickersRow};
use super::select_check::{SelectCheckRow, TransformerSelectCheckShellProps};
use super::selects::{Selects, SelectsRow};
use super::source_button::{DrawSourceButton, SourceButton, source_button_control};

/// What a Transformer Tool hands its shell: [`TransformerShellProps`] for a
/// `fields` output, [`TransformerTextShellProps`] for a `text` one. `K` is the
/// output kind, and only `compute` depends on it.
pub struct TransformerProps<K: Kind> {
    pub title: String,
    pub description: Option<String>,
    /// The tile's button that opens the Tool.
    pub trigger_label: &'static str,
    pub source_label: String,
    /// A sample input.
    pub source_placeholder: String,
    /// Names the output, and its Copy and Download buttons.
    pub result_label: String,
    /// The empty state, phrased as an instruction ("Paste JSON to format it").
    pub result_placeholder: String,
    /// The output for a source that is not blank, or why there is none. The
    /// reason shows in the status slot, never in a toast. `fn(&str) ->
    /// Result<Vec<Field>, String>` for a `fields` output, and `fn(&str) ->
    /// Result<String, String>` for a `text` one.
    pub compute: K::Compute,
}

/// The props of a `fields` output: rows of a label and a value, each with a
/// Copy. Its `compute` returns the rows.
pub type TransformerShellProps = TransformerProps<Fields>;

/// The props of a `text` output, `main`'s default `outputKind`: a block of
/// text, with a Copy in its label that takes all of it. Its `compute` returns
/// the text, which is shown and copied exactly as it is.
pub type TransformerTextShellProps = TransformerProps<Text>;

/// The props of a `text` output with a [`Choice`]: a row of buttons above the
/// status slot, `main`'s `renderControls`. Its `compute` takes the source and
/// the option chosen, and the output is named for the option
/// ([`Choice::result_label`]), so there is no `result_label` of its own.
pub struct TransformerChoiceShellProps {
    pub title: String,
    pub description: Option<String>,
    /// The tile's button that opens the Tool.
    pub trigger_label: &'static str,
    pub source_label: String,
    /// A sample input.
    pub source_placeholder: String,
    pub result_placeholder: String,
    pub choice: Choice,
    /// The text for a source that is not blank and the option chosen, or why
    /// there is none.
    pub compute: fn(&str, &str) -> Result<String, String>,
}

/// The props of a `text` output with a key field and a pair of [`Choice`]s,
/// `main`'s `renderControls` for HMAC Generator: the key, then a row of buttons
/// for each choice, above the status slot. The key is a second required input:
/// while it is empty the output is its placeholder, not an error. Reset and
/// closing clear it with the source, and nothing is saved.
pub struct TransformerKeyedShellProps {
    pub title: String,
    pub description: Option<String>,
    /// The tile's button that opens the Tool.
    pub trigger_label: &'static str,
    pub source_label: String,
    /// A sample input.
    pub source_placeholder: String,
    pub result_placeholder: String,
    pub key: KeyField,
    /// The output is named for the two options chosen, each choice naming its
    /// part ([`Choice::result_label`]): "HMAC-SHA-256 (hex)".
    pub choices: [Choice; 2],
    /// The text for a source that is not blank, a key that is not empty and
    /// the two options chosen, or why there is none.
    pub compute: fn(&str, &str, [&str; 2]) -> Result<String, String>,
}

/// The props of a `text` output with [`Options`]: a select and a row of
/// toggles above the status slot, `main`'s `renderControls` for Text Sort &
/// Dedupe. Its `compute` takes the source and what the row has chosen, which
/// [`Picked`](super::Picked) reads. A pick or a press runs the Tool at once.
pub struct TransformerOptionsShellProps {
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
    pub options: Options,
    /// The text for a source that is not blank and what the row has chosen, or
    /// why there is none.
    pub compute: fn(&str, &str) -> Result<String, String>,
}

/// The props of a `text` output with [`Selects`]: a row of selects above the
/// status slot, `main`'s `renderControls` for CSS Formatter. Its `compute`
/// takes the source and what the row has chosen, which
/// [`Picks`](super::Picks) reads. A pick runs the Tool at once.
pub struct TransformerSelectsShellProps {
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
    pub selects: Selects,
    /// The text for a source that is not blank and what the row has chosen, or
    /// why there is none.
    pub compute: fn(&str, &str) -> Result<String, String>,
}

// Not derived: a derive would ask `K` itself to be `Clone`.
impl<K: Kind> Clone for TransformerProps<K> {
    fn clone(&self) -> Self {
        Self {
            title: self.title.clone(),
            description: self.description.clone(),
            trigger_label: self.trigger_label,
            source_label: self.source_label.clone(),
            source_placeholder: self.source_placeholder.clone(),
            result_label: self.result_label.clone(),
            result_placeholder: self.result_placeholder.clone(),
            compute: self.compute,
        }
    }
}

/// What the shell takes of a Tool's props, whatever the output kind: the
/// `compute` of its kind, and how its output is drawn.
#[derive(Clone)]
pub(super) struct Tool {
    pub(super) title: String,
    pub(super) description: Option<String>,
    pub(super) trigger_label: &'static str,
    pub(super) source_label: String,
    pub(super) source_placeholder: String,
    pub(super) result_label: String,
    pub(super) result_placeholder: String,
    pub(super) compute: Compute,
    pub(super) draw: Draw,
    /// The controls row, built by the Tool's constructor so that only a Tool
    /// with one holds the drawing.
    pub(super) controls: Option<ControlSet>,
    /// The source button, and how it is drawn. Only a Tool with one holds the
    /// drawing.
    pub(super) source_button: Option<SourceControl>,
    /// What a valid result says in the status slot.
    pub(super) notices: Option<Notices>,
}

/// A [`SourceButton`] and the function that draws it.
#[derive(Clone, Copy)]
pub(super) struct SourceControl {
    pub(super) button: SourceButton,
    pub(super) draw: DrawSourceButton,
}

impl PartialEq for SourceControl {
    fn eq(&self, other: &Self) -> bool {
        self.button == other.button && std::ptr::fn_addr_eq(self.draw, other.draw)
    }
}

impl Tool {
    /// This Tool with a [`SourceButton`] above its status slot.
    pub(super) fn with_source_button(self, button: SourceButton) -> Self {
        Self {
            source_button: Some(SourceControl {
                button,
                draw: source_button_control,
            }),
            ..self
        }
    }
}

impl Tool {
    /// This Tool with a [`Pickers`] row above its status slot, which names the
    /// output as the Tool does.
    pub(super) fn with_pickers(self, pickers: Pickers) -> Self {
        let row = PickersRow {
            pickers,
            result_label: self.result_label.clone(),
        };
        Self {
            controls: Some(ControlSet::new(row)),
            ..self
        }
    }
}

/// A `text` Tool with a controls row: the props every such Tool has, which
/// `compute` of the Tool's own kind runs, and the row its constructor builds.
macro_rules! controlled_tool {
    ($props:ident, $compute:expr, $controls:expr) => {
        Tool {
            title: $props.title,
            description: $props.description,
            trigger_label: $props.trigger_label,
            source_label: $props.source_label,
            source_placeholder: $props.source_placeholder,
            result_label: String::new(),
            result_placeholder: $props.result_placeholder,
            compute: $compute,
            draw: Text::DRAW,
            controls: Some(ControlSet::new($controls)),
            source_button: None,
            notices: None,
        }
    };
}

impl From<TransformerChoiceShellProps> for Tool {
    fn from(props: TransformerChoiceShellProps) -> Self {
        controlled_tool!(props, Compute::Chosen(props.compute), Single(props.choice))
    }
}

impl From<TransformerOptionsShellProps> for Tool {
    fn from(props: TransformerOptionsShellProps) -> Self {
        let row = OptionsRow {
            options: props.options,
            result_label: props.result_label,
        };
        controlled_tool!(props, Compute::Chosen(props.compute), row)
    }
}

impl From<TransformerSelectsShellProps> for Tool {
    fn from(props: TransformerSelectsShellProps) -> Self {
        let row = SelectsRow {
            selects: props.selects,
            result_label: props.result_label,
        };
        controlled_tool!(props, Compute::Chosen(props.compute), row)
    }
}

impl From<TransformerSelectCheckShellProps> for Tool {
    fn from(props: TransformerSelectCheckShellProps) -> Self {
        let row = SelectCheckRow {
            controls: props.controls,
            result_label: props.result_label,
        };
        controlled_tool!(props, Compute::Chosen(props.compute), row)
    }
}

impl From<TransformerKeyedShellProps> for Tool {
    fn from(props: TransformerKeyedShellProps) -> Self {
        let controls = Keyed {
            key: props.key,
            choices: props.choices,
        };
        controlled_tool!(props, Compute::Keyed(props.compute), controls)
    }
}

impl<K: Kind> From<TransformerProps<K>> for Tool {
    fn from(props: TransformerProps<K>) -> Self {
        Self {
            title: props.title,
            description: props.description,
            trigger_label: props.trigger_label,
            source_label: props.source_label,
            source_placeholder: props.source_placeholder,
            result_label: props.result_label,
            result_placeholder: props.result_placeholder,
            compute: K::compute(props.compute),
            draw: K::DRAW,
            controls: None,
            source_button: None,
            notices: None,
        }
    }
}

/// Two Tools never share a `compute`, so its address tells them apart.
impl PartialEq for Tool {
    fn eq(&self, other: &Self) -> bool {
        self.compute == other.compute
            && std::ptr::fn_addr_eq(self.draw, other.draw)
            && self.controls == other.controls
            && self.source_button == other.source_button
            && noted::same(self.notices, other.notices)
            && (&self.title, &self.description, self.trigger_label)
                == (&other.title, &other.description, other.trigger_label)
            && (&self.source_label, &self.source_placeholder)
                == (&other.source_label, &other.source_placeholder)
            && (&self.result_label, &self.result_placeholder)
                == (&other.result_label, &other.result_placeholder)
    }
}
