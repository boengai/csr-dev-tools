//! The Tool's question to the bridge, and what its answer becomes. The bridge
//! parses the document once and keeps it while the text is the same, as
//! `main`'s `createCachedJsonParser` does; this keeps a document it refused.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use bridges::BridgeError;
use bridges::jsonpath::{self, Match};
use dioxus::core::spawn_forever;
use logic_jsonpath::{Refused, Row, shown, why};
use ui::components::field_list::Field;
use ui::shells::transformer::Answer;
use ui::text::trim_js;

/// What evaluates: the bridge on the page, and a stand-in in the tests, since
/// the host has no browser to load a bridge in.
pub(crate) trait Engine {
    async fn evaluate(&self, document: &str, path: &str) -> Result<Vec<Match>, BridgeError>;
}

struct Bridge;

impl Engine for Bridge {
    async fn evaluate(&self, document: &str, path: &str) -> Result<Vec<Match>, BridgeError> {
        jsonpath::evaluate(&platform::bridges::JSONPATH.to_string(), document, path).await
    }
}

thread_local! {
    static REFUSED: Rc<RefCell<Refused>> = Rc::default();
    /// Whether the bridge has been asked since it last forgot.
    static ASKED: Cell<bool> = const { Cell::new(false) };
}

pub(crate) async fn on_the_page(source: String, expression: String) -> Result<Answer, String> {
    ASKED.set(true);
    let refused = REFUSED.with(Rc::clone);
    answer(&Bridge, &refused, &source, &expression).await
}

/// Drops the document kept for the Tool that closed: `main`'s goes with its
/// component, and a filter can have written into it. The bridge forgets the one
/// it parsed when other text fails to parse, which a blank one does.
pub(crate) fn forget() {
    REFUSED.with(|refused| refused.borrow_mut().clear());
    // A bridge never asked holds nothing, and need not be fetched now.
    if ASKED.replace(false) {
        spawn_forever(async {
            drop(Bridge.evaluate("", "").await);
        });
    }
}

/// The rows for `source` and `expression`, or why there are none.
pub(crate) async fn answer(
    engine: &impl Engine,
    refused: &RefCell<Refused>,
    source: &str,
    expression: &str,
) -> Result<Answer, String> {
    if let Some(known) = refused.borrow().why(source) {
        return Err(known.to_owned());
    }
    match engine.evaluate(source, expression).await {
        Ok(matches) => {
            refused.borrow_mut().clear();
            Ok(rows_of(expression, matches))
        }
        Err(BridgeError::Load(message)) => Err(why(message)),
        Err(BridgeError::Engine(message)) => {
            let message = why(message);
            // A blank path only parses. If that throws too, the document is
            // why, whatever the expression.
            let document = engine.evaluate(source, "").await.is_err();
            if document {
                refused.borrow_mut().keep(source, &message);
            } else {
                refused.borrow_mut().clear();
            }
            Err(message)
        }
    }
}

fn rows_of(expression: &str, matches: Vec<Match>) -> Answer {
    let found = matches
        .into_iter()
        .map(|found| (found.path, found.value_json));
    let shown = shown(trim_js(expression), found);
    Answer {
        rows: shown.rows.into_iter().map(field).collect(),
        copy_all: shown.copy_all,
    }
}

fn field(row: Row) -> Field {
    let field = Field::new(row.label, row.value);
    if row.copy {
        field
    } else {
        field.without_copy()
    }
}
