//! What the Tool saves under its key: `main`'s `TimezoneConverterInput`, in the
//! order it saves it.

use logic_timezone_converter::initial_targets;
use serde::{Deserialize, Serialize};
use ui::shells::transformer::{Chosen, Stored};

use crate::browser::local_zone;

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Fields {
    /// The date and time, `YYYY-MM-DD HH:mm`, read in `source_tz`.
    source: String,
    source_tz: String,
    target_tz_ids: Vec<String>,
}

/// `main`'s defaults: nothing typed, the page's own zone, and the default
/// targets but that zone.
impl Default for Fields {
    fn default() -> Self {
        let source_tz = local_zone();
        Self {
            source: String::new(),
            target_tz_ids: initial_targets(&source_tz),
            source_tz,
        }
    }
}

impl Stored for Fields {
    fn restored(self) -> (String, Option<String>) {
        let chosen = Chosen::encode(&self.source_tz, &self.target_tz_ids);
        (self.source, Some(chosen))
    }

    fn of(source: &str, chosen: &str) -> Self {
        let chosen = Chosen::of(chosen);
        Self {
            source: source.to_owned(),
            source_tz: chosen.source().to_owned(),
            target_tz_ids: chosen.targets().map(str::to_owned).collect(),
        }
    }
}
