//! The constructors of a Tool with a controls row that saves nothing.

use super::{
    Pickers, Tool, ToolView, Transformer, TransformerChoiceShellProps, TransformerKeyedShellProps,
    TransformerShellProps, text_source, textarea_source,
};

impl ToolView<Transformer> {
    /// A Transformer Tool's view with a [`Pickers`] row above the status slot,
    /// `main`'s `renderControls` for Unix Timestamp: two fields that show the
    /// source and write it, and a button that sets it. Its source is a one-line
    /// `text` field and its output is `fields`, and it saves nothing.
    pub fn transformer_pickers(tool: TransformerShellProps, pickers: Pickers) -> Self {
        Self::shell(Tool::from(tool).with_pickers(pickers), text_source, None)
    }

    /// A Transformer Tool's view whose source is a `textarea` and whose
    /// `text` output follows a [`Choice`].
    pub fn transformer_textarea_choice(tool: TransformerChoiceShellProps) -> Self {
        Self::shell(Tool::from(tool), textarea_source, None)
    }

    /// A Transformer Tool's view whose source is a `textarea` and whose `text`
    /// output follows a key and a pair of [`Choice`]s. It saves nothing.
    pub fn transformer_textarea_keyed(tool: TransformerKeyedShellProps) -> Self {
        Self::shell(Tool::from(tool), textarea_source, None)
    }
}
