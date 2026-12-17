//! What the Tool saves: `main`'s `YamlInput`, `{ source, indent, sortKeys }`.

use serde::{Deserialize, Serialize};
use ui::shells::transformer::{Picked, Stored};

use super::DEFAULT_INDENT;

/// An indent that is no number, or the box that is no boolean, takes the
/// default when saved fields are read (strict by type, ADR-0032 §4).
#[derive(Deserialize, Serialize)]
pub(super) struct Fields {
    pub(super) source: String,
    pub(super) indent: u8,
    #[serde(rename = "sortKeys")]
    pub(super) sort_keys: bool,
}

/// `main`'s `INITIAL`: two spaces and the keys in source order.
impl Default for Fields {
    fn default() -> Self {
        Self {
            source: String::new(),
            indent: DEFAULT_INDENT,
            sort_keys: false,
        }
    }
}

impl Stored for Fields {
    fn restored(self) -> (String, Option<String>) {
        let indent = self.indent.to_string();
        (
            self.source,
            Some(Picked::encode(&indent, &[self.sort_keys])),
        )
    }

    fn of(source: &str, chosen: &str) -> Self {
        let picked = Picked::of(chosen);
        Self {
            source: source.to_owned(),
            indent: picked.option().parse().unwrap_or(DEFAULT_INDENT),
            sort_keys: picked.is_on(0),
        }
    }
}
