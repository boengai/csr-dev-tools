//! What a Tool with a zones row hands its shell.

use registry::StorageKey;

use super::{Zones, ZonesRow};
use crate::components::field_list::Field;
use crate::entry::{ToolView, Transformer};
use crate::shells::transformer::Stored;
use crate::shells::transformer::controls::ControlSet;
use crate::shells::transformer::kind::{Compute, Fields, Kind};
use crate::shells::transformer::saved;
use crate::shells::transformer::source::text_source;
use crate::shells::transformer::tool::Tool;

/// The props of a `fields` output with [`Zones`]: a source zone, a Now button
/// and the target zones above the status slot, `main`'s `renderControls` for
/// Timezone Converter. Its `compute` takes the source and what the row has
/// chosen, which [`Chosen`](super::Chosen) reads, and returns the rows. A pick,
/// a star or a press runs the Tool at once.
pub struct TransformerZonesShellProps {
    pub title: String,
    pub description: Option<String>,
    /// The tile's button that opens the Tool.
    pub trigger_label: &'static str,
    pub source_label: String,
    /// A sample input.
    pub source_placeholder: String,
    pub result_placeholder: String,
    pub zones: Zones,
    /// The rows for a source that is not blank and what the row has chosen, or
    /// why there are none.
    pub compute: fn(&str, &str) -> Result<Vec<Field>, String>,
}

impl From<TransformerZonesShellProps> for Tool {
    fn from(props: TransformerZonesShellProps) -> Self {
        Self {
            result_label: String::new(),
            draw: Fields::DRAW,
            compute: Compute::ChosenFields(props.compute),
            controls: Some(ControlSet::new(ZonesRow { zones: props.zones })),
            title: props.title,
            description: props.description,
            trigger_label: props.trigger_label,
            source_label: props.source_label,
            source_placeholder: props.source_placeholder,
            result_placeholder: props.result_placeholder,
            source_button: None,
            notices: None,
            second: None,
        }
    }
}

impl ToolView<Transformer> {
    /// A Transformer Tool's view whose source is a one-line `text` field and
    /// whose `fields` output follows [`Zones`]: a source zone, a Now button
    /// and a list of target zones. What they hold is saved with the source
    /// under `storage_key`, as the fields `F` the Tool names ([`Stored`]), and
    /// restored on mount.
    pub fn transformer_zones_saved<F: Stored>(
        tool: TransformerZonesShellProps,
        storage_key: StorageKey,
    ) -> Self {
        Self::shell(Tool::from(tool), text_source, Some(saved::<F>(storage_key)))
    }
}
