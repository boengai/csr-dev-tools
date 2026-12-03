//! The Tool's body: the SDL it holds, what it was read as, and what the visitor
//! has picked in the browser.

use std::cmp::Ordering;
use std::rc::Rc;
use std::time::Duration;

use dioxus::prelude::*;
use logic_graphql_schema::{SchemaInfo, is_blank, parse_schema};
use platform::timers::Timeout;
use registry::StorageKey;
use ui::saved_text::use_saved_text;

use crate::sample::SAMPLE_SCHEMA;
use crate::view::Screen;

/// How long the visitor must pause before a typed SDL is read, as on `main`'s
/// `useToolInput`.
const PAUSE: Duration = Duration::from_millis(300);

/// A schema read, which the page compares by where it is rather than by what it
/// holds: the page asks on every keystroke whether it changed.
#[derive(Clone, Debug)]
pub(crate) struct Schema(pub(crate) Rc<SchemaInfo>);

impl PartialEq for Schema {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

/// What the SDL was last read as: a schema, the error that stopped it, or
/// neither while the SDL is blank.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Outcome {
    pub(crate) error: Option<String>,
    pub(crate) schema: Option<Schema>,
}

/// `a.localeCompare(b)`, which the browser's collator answers. Where there is
/// none (the native tests), the bytes' order.
fn locale_order(a: &str, b: &str) -> Ordering {
    platform::locale::compare(a, b).unwrap_or_else(|_| a.cmp(b))
}

/// An SDL read. A blank one is neither a schema nor an error.
pub(crate) fn read(sdl: &str) -> Outcome {
    if is_blank(sdl) {
        return Outcome::default();
    }
    match parse_schema(sdl, locale_order) {
        Ok(schema) => Outcome {
            error: None,
            schema: Some(Schema(Rc::new(schema))),
        },
        Err(error) => Outcome {
            error: Some(error.to_string()),
            schema: None,
        },
    }
}

/// The state of the Tool, which lives as long as the body is shown. A typed SDL
/// is read after the pause, with the timer held here: typing again replaces it,
/// so only the last of a burst of keystrokes is read. A blank one clears the
/// page at once, and the example is read at once. The SDL saved is read on the
/// first render, so a restored page has no flash of the empty prompt.
#[component]
pub(crate) fn Viewer() -> Element {
    let mut saved = use_saved_text(StorageKey::GRAPHQL_SCHEMA_VIEWER);
    let mut outcome = use_signal(|| read(&saved.get()));
    let mut pending = use_signal(|| None::<Timeout>);
    let mut filter = use_signal(String::new);
    let mut selected = use_signal(|| None::<String>);
    let mut fault = use_signal(|| None::<String>);
    rsx! {
        Screen {
            sdl: saved.get(),
            outcome: outcome(),
            fault: fault(),
            filter: filter(),
            selected: selected(),
            on_input: move |sdl: String| {
                saved.typed(sdl.clone());
                pending.set(None);
                if is_blank(&sdl) {
                    outcome.set(Outcome::default());
                    return;
                }
                let later = sdl.clone();
                match Timeout::start(PAUSE, move || outcome.set(read(&later))) {
                    Ok(timeout) => pending.set(Some(timeout)),
                    // The host has no timers, so it reads at once.
                    Err(_) => outcome.set(read(&sdl)),
                }
            },
            on_example: move |()| {
                pending.set(None);
                saved.set(SAMPLE_SCHEMA.to_owned());
                outcome.set(read(SAMPLE_SCHEMA));
            },
            on_fault: move |message: String| fault.set(Some(message)),
            on_filter: move |text: String| filter.set(text),
            on_select: move |name: String| selected.set(Some(name)),
        }
    }
}
