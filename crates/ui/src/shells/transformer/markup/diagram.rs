//! A diagram an Engine draws from code, `main`'s Mermaid Renderer: the `markup`
//! output with Download buttons, a row of examples above the status slot, and
//! in the slot a button that repairs a source the Engine refused.
//!
//! The diagram comes from an Engine bridge, which `compute` cannot wait for. So
//! `compute` only hands the output the source, and the output asks the Tool for
//! the diagram ([`Diagrammed::draw`]). Why there is none shows in the status
//! slot, as SVG Viewer's late error does. While the next diagram is awaited,
//! the last answer stays, as `main` keeps its result until the next run.
//!
//! On opening, an older saved draft is moved to the key, and a Tool handoff
//! waiting for Mermaid Renderer, the form's one user, takes the source's place.

mod controls;
mod open;
mod output;

use std::future::Future;
use std::pin::Pin;

use bridges::{BridgeError, SanitizedMarkup};
use registry::StorageKey;

use self::controls::ExamplesRow;
use self::open::open_diagram;
use self::output::diagram_output;
use crate::entry::{ToolView, Transformer};
use crate::shells::transformer::controls::ControlSet;
use crate::shells::transformer::saved::Storage;
use crate::shells::transformer::tool::Tool;
use crate::shells::transformer::{Compute, Preset, code_source};

/// A drawn diagram.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Diagram {
    /// The sanitised SVG, which each [`DiagramFile`] is made of. The pane
    /// shows and copies the markup pass over it, as `main`'s does.
    pub svg: SanitizedMarkup,
    /// What the status slot says of it.
    pub notices: Vec<String>,
}

/// A repair of a source the Engine refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Repair {
    /// What the button says.
    pub label: String,
    /// The source a press sets, which runs the Tool and is saved at once.
    pub source: String,
}

/// The bytes of a [`DiagramFile`], or why there are none.
pub type FileBytes = Pin<Box<dyn Future<Output = Result<Vec<u8>, String>>>>;

/// A file of the diagram, saved by a button in the output's label.
pub struct DiagramFile {
    /// Names the button: "Download SVG".
    pub label: &'static str,
    pub filename: &'static str,
    pub mime_type: &'static str,
    /// The file, made of [`Diagram::svg`].
    pub bytes: fn(SanitizedMarkup) -> FileBytes,
}

/// A Tool whose diagram an Engine bridge draws from its source.
pub trait Diagrammed: 'static {
    /// The sources offered as buttons, in the order they come.
    const EXAMPLES: &'static [Preset];

    /// The files the diagram can be saved as.
    const FILES: &'static [DiagramFile];

    /// The key an older version saved its source under, as a bare string.
    const OLDER_KEY: StorageKey;

    /// The diagram of a source that is not blank. An
    /// [`Engine`](BridgeError::Engine) error is the source's, and shows in the
    /// status slot with what [`repair`](Self::repair) offers for it.
    fn draw(source: String) -> impl Future<Output = Result<Diagram, BridgeError>>;

    /// What would repair `source`, which the Engine refused with `error`.
    fn repair(source: &str, error: &str) -> Option<Repair>;
}

/// The props of a diagram over a code source, which the Tool's [`Diagrammed`]
/// draws.
pub struct TransformerDiagramShellProps {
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
}

/// What the shell's pipeline runs: not the diagram, but the source the output
/// asks the Tool about.
#[expect(
    clippy::unnecessary_wraps,
    reason = "`Compute::Text` takes a `compute` that can fail"
)]
fn request(source: &str) -> Result<String, String> {
    Ok(source.to_owned())
}

fn diagram_tool<D: Diagrammed>(props: TransformerDiagramShellProps) -> Tool {
    Tool {
        title: props.title,
        description: props.description,
        trigger_label: props.trigger_label,
        source_label: props.source_label,
        source_placeholder: props.source_placeholder,
        result_label: String::new(),
        result_placeholder: props.result_placeholder,
        compute: Compute::Text(request),
        draw: diagram_output::<D>,
        controls: Some(ControlSet::new(ExamplesRow {
            examples: D::EXAMPLES,
            result_label: props.result_label,
        })),
        source_button: None,
        notices: None,
        second: None,
    }
}

impl ToolView<Transformer> {
    /// A Transformer Tool's view with a code source, saved under `storage_key`,
    /// and the diagram its [`Diagrammed`] draws.
    pub fn transformer_code_diagram_saved<D: Diagrammed>(
        tool: TransformerDiagramShellProps,
        storage_key: StorageKey,
    ) -> Self {
        Self::shell(
            diagram_tool::<D>(tool),
            code_source,
            Some(Storage {
                key: storage_key,
                open: open_diagram::<D>,
            }),
        )
    }
}

#[cfg(test)]
mod tests;
