//! What the Tool opens on, what the examples row and the repair button do, and
//! what the output makes of a drawing.

use std::future::ready;
use std::rc::Rc;

use bridges::BridgeError;
use bridges::dompurify::sanitize_markup;
use dioxus::prelude::*;
use persist::{MemoryStore, Store};

use super::controls::repair_button;
use super::open::open_from;
use super::output::{Drawn, Form, diagram_output};
use super::*;
use crate::components::code_field::tests::settle;
use crate::components::field_list::Field;
use crate::shells::transformer::choice::tests::{drawn, of};
use crate::shells::transformer::controls::{ControlSet, Controls};
use crate::shells::transformer::query::Run;
use crate::shells::transformer::run::{Transform, use_transform};
use crate::shells::transformer::status::use_status;
use crate::test_support::click::{click, click_listeners, with_clicks};
use crate::test_support::stores::{Closed, Flaky, Undeletable};

mod drawing;
mod saving;

/// Draws a diagram that holds no markup, which is all the host's bridge facade
/// can make, and notes its source. It refuses `bad`, and cannot load for
/// `offline`. It knows how to repair `bad` alone.
struct Echo;

impl Diagrammed for Echo {
    const EXAMPLES: &'static [Preset] = &[
        Preset {
            label: "One",
            source: "one",
        },
        Preset {
            label: "Two",
            source: "two",
        },
    ];

    const FILES: &'static [DiagramFile] = &[DiagramFile {
        label: "SVG",
        filename: "echo.svg",
        mime_type: "image/svg+xml",
        bytes: |svg| Box::pin(ready(Ok(svg.as_str().as_bytes().to_vec()))),
    }];

    const OLDER_KEY: StorageKey = StorageKey::JSON_DIFF;

    async fn draw(source: String) -> Result<Diagram, BridgeError> {
        match source.as_str() {
            "bad" => Err(BridgeError::Engine("no such diagram".to_owned())),
            "offline" => Err(BridgeError::Load("no engine".to_owned())),
            _ => Ok(Diagram {
                svg: sanitize_markup("", "").await?,
                notices: vec![format!("drew {source}")],
            }),
        }
    }

    fn repair(source: &str, error: &str) -> Option<Repair> {
        (source == "bad").then(|| Repair {
            label: format!("Fix {error}"),
            source: "good".to_owned(),
        })
    }
}

fn props() -> TransformerDiagramShellProps {
    TransformerDiagramShellProps {
        title: "T".to_owned(),
        description: None,
        trigger_label: "Go",
        source_label: "S".to_owned(),
        source_placeholder: String::new(),
        result_label: "Preview",
        result_placeholder: "Nothing yet".to_owned(),
    }
}

fn pipeline() -> Transform {
    use_transform(Compute::Text(request), "", None)
}

const KEY: &str = "csr-dev-tools-test";
const OLDER: &str = "csr-dev-tools-test-code";
const HANDOFF: &str = "csr-dev-tools-handoff-mermaid-renderer";

/// What a Tool opening over `entries` opens on, and what is then stored.
fn opened(entries: &[(&str, &str)]) -> (String, Vec<(String, String)>) {
    let store = Rc::new(MemoryStore::default());
    for (key, text) in entries {
        store.set(key, text).unwrap();
    }
    let (_, source, _) = open_from(&(store.clone() as Rc<dyn Store>), OLDER, KEY);
    (source, store.snapshot().into_iter().collect())
}

fn stored(source: &str) -> Vec<(String, String)> {
    vec![(KEY.to_owned(), format!(r#"{{"source":"{source}"}}"#))]
}

#[test]
fn the_tool_opens_on_its_saved_source_and_writes_nothing() {
    assert_eq!(
        opened(&[(KEY, r#"{"source":"mine"}"#)]),
        ("mine".to_owned(), stored("mine"))
    );
    assert_eq!(opened(&[]), (String::new(), vec![]));
}

#[test]
fn an_older_draft_is_moved_and_opened() {
    assert_eq!(
        opened(&[(OLDER, r#""old""#)]),
        ("old".to_owned(), stored("old"))
    );
}

/// The handoff wins over what is saved, is saved at once and is gone.
#[test]
fn a_handoff_takes_the_sources_place() {
    for saved in [(KEY, r#"{"source":"mine"}"#), (OLDER, r#""old""#)] {
        assert_eq!(
            opened(&[saved, (HANDOFF, "handed")]),
            ("handed".to_owned(), stored("handed")),
            "{saved:?}"
        );
    }
}

/// `main` takes an empty payload off the channel and changes nothing else.
#[test]
fn an_empty_handoff_is_taken_and_changes_nothing() {
    assert_eq!(
        opened(&[(KEY, r#"{"source":"mine"}"#), (HANDOFF, "")]),
        ("mine".to_owned(), stored("mine"))
    );
}

#[test]
fn a_handoff_that_cannot_be_saved_is_still_opened() {
    let store = Rc::new(Flaky::failing());
    store.inner.set(HANDOFF, "handed").unwrap();
    let (saving, source, _) = open_from(&(store.clone() as Rc<dyn Store>), OLDER, KEY);
    assert_eq!(source, "handed");
    assert!(store.inner.snapshot().is_empty(), "taken, not yet saved");
    store.failing.set(false);
    saving.flush();
    assert_eq!(
        store.inner.snapshot().into_iter().collect::<Vec<_>>(),
        stored("handed")
    );
}

/// A handoff that stays in storage would seed every later visit, so one that
/// cannot be deleted is not taken: the Tool opens on its saved source (#724).
#[test]
fn a_handoff_that_cannot_be_deleted_is_not_opened() {
    let store = Rc::new(Undeletable {
        inner: MemoryStore::default(),
    });
    store.inner.set(KEY, r#"{"source":"mine"}"#).unwrap();
    store.inner.set(HANDOFF, "handed").unwrap();
    for _ in 0..2 {
        let (_, source, _) = open_from(&(store.clone() as Rc<dyn Store>), OLDER, KEY);
        assert_eq!(source, "mine");
    }
    assert_eq!(store.inner.snapshot()[KEY], r#"{"source":"mine"}"#);
}

#[test]
fn unreadable_storage_opens_an_empty_tool() {
    let (_, source, _) = open_from(&(Rc::new(Closed) as Rc<dyn Store>), OLDER, KEY);
    assert_eq!(source, "");
}

#[test]
fn the_pipeline_hands_the_output_the_source() {
    assert_eq!(request("a\nb"), Ok("a\nb".to_owned()));
    let tool = diagram_tool::<Echo>(props());
    let controls = tool.controls.as_ref().map(ControlSet::get);
    assert_eq!(
        controls.map(|row| (row.initial(), row.label(""))),
        Some((String::new(), "Preview".to_owned()))
    );
    assert!(tool == tool.clone());
}
