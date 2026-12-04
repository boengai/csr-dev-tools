//! What the source was read as, and what of it the visitor has picked.

use std::cmp::Ordering;
use std::rc::Rc;

use logic_parsers::{Detail, Entry, ProtobufSchemaInfo, detail, entries, is_blank, read_schema};

/// A schema read and listed, which the page compares by where it is rather than
/// by what it holds: it asks on every keystroke whether it changed.
#[derive(Clone, Debug)]
pub(crate) struct Schema(Rc<Listed>);

#[derive(Debug)]
struct Listed {
    schema: ProtobufSchemaInfo,
    /// Every message and enum, in the order the list shows them.
    entries: Vec<Entry>,
}

impl PartialEq for Schema {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

impl Schema {
    pub(crate) fn entries(&self) -> &[Entry] {
        &self.0.entries
    }

    fn pick(&self, full_name: &str) -> Option<&Entry> {
        self.entries()
            .iter()
            .find(|entry| entry.full_name == full_name)
    }
}

/// What the source was last read as: nothing while it is blank, the error that
/// stopped it, or a schema.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) enum Reading {
    #[default]
    Blank,
    Refused(String),
    Understood(Schema),
}

impl Reading {
    pub(crate) fn error(&self) -> Option<&str> {
        match self {
            Self::Refused(message) => Some(message),
            _ => None,
        }
    }
}

/// `a.localeCompare(b)`, which the browser's collator answers. Where there is
/// none (the native tests), the bytes' order.
fn locale_order(a: &str, b: &str) -> Ordering {
    platform::locale::compare(a, b).unwrap_or_else(|_| a.cmp(b))
}

/// A source read. A blank one is neither a schema nor an error.
pub(crate) fn read(source: &str) -> Reading {
    if is_blank(source) {
        return Reading::Blank;
    }
    match read_schema(source) {
        Ok(schema) => {
            let entries = entries(&schema, locale_order);
            Reading::Understood(Schema(Rc::new(Listed { schema, entries })))
        }
        Err(error) => Reading::Refused(error.to_string()),
    }
}

/// The most text of a sample the page shows, in bytes. A browser lays out a few
/// MiB in a moment and tens of MiB it does not, and `logic-parsers` writes up to
/// 64 MiB. `main` shows none past about 100,000 lines (its stack ends), so this
/// is more than `main` ever showed.
const MAX_SHOWN_BYTES: usize = 4 * 1024 * 1024;

/// What the page shows of `detail`: all of it, or why not.
pub(crate) fn shown(detail: Detail) -> Result<Rc<Detail>, String> {
    if detail.display.len() > MAX_SHOWN_BYTES {
        return Err(format!(
            "Sample is too large to show (more than {} MiB)",
            MAX_SHOWN_BYTES / (1024 * 1024)
        ));
    }
    Ok(Rc::new(detail))
}

/// The entry picked, and what it shows.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Picked {
    /// What the list marks the entry by.
    pub(crate) id: String,
    pub(crate) name: String,
    /// The sample or the values, or why there is none. A sample that cannot be
    /// made leaves the entry picked, and the detail says why. Shared, so that the page, which draws again on every keystroke, does not
    /// copy a sample of megabytes each time.
    pub(crate) detail: Result<Rc<Detail>, String>,
}

/// The entry named `full_name`, if the schema read has it. The pick is a name the
/// page keeps while the source changes, so it holds as long as an entry of that
/// name is there.
pub(crate) fn pick(reading: &Reading, full_name: Option<&str>) -> Option<Picked> {
    let (Reading::Understood(schema), Some(full_name)) = (reading, full_name) else {
        return None;
    };
    let entry = schema.pick(full_name)?;
    Some(Picked {
        id: entry.full_name.clone(),
        name: entry.name.clone(),
        detail: detail(&schema.0.schema, entry)?.and_then(shown),
    })
}
