//! What the Tool asks its bridges and makes of the answers, the fix it offers
//! and the files it writes. The engines' own cases are the bridges' specs.

use std::cell::RefCell;
use std::future::{Future, ready};
use std::pin::pin;
use std::task::{Context, Poll, Waker};

use bridges::SanitizedMarkup;
use bridges::dompurify::sanitize_diagram;
use bridges::mermaid::Rendered;

use super::*;
use crate::draw::{Engine, UNSAID, drawn};

/// Draws what it was told to, and keeps what it was asked.
struct Stand {
    rendered: Result<Rendered, BridgeError>,
    sanitized: Option<BridgeError>,
    asked: RefCell<Vec<String>>,
}

impl Stand {
    fn drawing(hidden_math_labels: u32) -> Self {
        Self::answering(Ok(Rendered {
            diagram_type: "flowchart-v2".to_owned(),
            hidden_math_labels,
            svg: "<svg id=\"drawn\"></svg>".to_owned(),
        }))
    }

    fn answering(rendered: Result<Rendered, BridgeError>) -> Self {
        Self {
            rendered,
            sanitized: None,
            asked: RefCell::default(),
        }
    }
}

impl Engine for Stand {
    async fn render(&self, source: &str) -> Result<Rendered, BridgeError> {
        self.asked.borrow_mut().push(format!("render {source}"));
        ready(self.rendered.clone()).await
    }

    async fn sanitize(&self, svg: &str) -> Result<SanitizedMarkup, BridgeError> {
        self.asked.borrow_mut().push(format!("sanitize {svg}"));
        match &self.sanitized {
            Some(error) => Err(error.clone()),
            // The host's only sanitised markup is the empty one.
            None => sanitize_diagram("", "").await,
        }
    }
}

/// A stand-in's future never waits, so one poll finishes it.
fn now<T>(future: impl Future<Output = T>) -> T {
    let polled = pin!(future).poll(&mut Context::from_waker(Waker::noop()));
    let Poll::Ready(value) = polled else {
        panic!("a stand-in never waits")
    };
    value
}

#[test]
fn what_mermaid_drew_is_sanitised_before_it_is_handed_on() {
    let engine = Stand::drawing(0);
    let diagram = now(drawn(&engine, "flowchart TD\n    A --> B")).unwrap();
    assert_eq!(diagram.svg.as_str(), "");
    assert_eq!(diagram.notices, Vec::<String>::new());
    assert_eq!(
        engine.asked.take(),
        [
            "render flowchart TD\n    A --> B",
            "sanitize <svg id=\"drawn\"></svg>"
        ]
    );
}

#[test]
fn math_labels_left_out_are_said_under_the_diagram() {
    let diagram = now(drawn(&Stand::drawing(2), "x")).unwrap();
    assert_eq!(
        diagram.notices,
        ["2 math labels ($$…$$) can't be drawn, so they're left out of the diagram."]
    );
}

#[test]
fn a_refused_source_gives_mermaids_message_or_the_fallback() {
    for (said, shown) in [
        ("Parse error on line 1", "Parse error on line 1"),
        ("", UNSAID),
    ] {
        let engine = Stand::answering(Err(BridgeError::Engine(said.to_owned())));
        assert_eq!(
            now(drawn(&engine, "x")),
            Err(BridgeError::Engine(shown.to_owned()))
        );
        assert_eq!(engine.asked.take(), ["render x"]);
    }
}

#[test]
fn a_bridge_that_did_not_load_stays_a_load_failure() {
    let load = BridgeError::Load("offline".to_owned());
    let engine = Stand::answering(Err(load.clone()));
    assert_eq!(now(drawn(&engine, "x")), Err(load.clone()));

    let mut engine = Stand::drawing(0);
    engine.sanitized = Some(load.clone());
    assert_eq!(now(drawn(&engine, "x")), Err(load));
}

#[test]
fn the_fix_is_offered_by_name_with_the_rewritten_source() {
    assert_eq!(
        Mermaid::repair("graph TD\n    A --> B", "boom"),
        Some(Repair {
            label: "Auto-fix: Replace deprecated \"graph\" with modern \"flowchart\" syntax"
                .to_owned(),
            source: "flowchart TD\n    A --> B".to_owned(),
        })
    );
    assert_eq!(Mermaid::repair("flowchart TD\n    A -->", "boom"), None);
}

/// Where the Tool offers a fix, it changes the source: the shell shows its
/// button from this answer alone, so a fix equal to the source would be a
/// button that does nothing.
#[test]
fn a_fix_that_is_offered_changes_the_source() {
    let boxes = [
        "sequenceDiagram\n    box Aqua Team\n        A->>B: hi\n    end",
        "sequenceDiagram\n    box Team\n        participant A\n    end",
        "sequenceDiagram\n    box Team\n        A->>B: hi",
        "sequenceDiagram\n    box Aqua Team\n        participant A as x#59; Out -> Next\n    end",
        "sequenceDiagram\n    A -->\n    B",
    ];
    let examples = Mermaid::EXAMPLES.iter().map(|one| one.source);
    for source in boxes.into_iter().chain(examples) {
        for error in [
            "boom",
            "Parse error on line 3: Expecting 'end', got 'ACTOR'",
        ] {
            if let Some(repair) = Mermaid::repair(source, error) {
                assert_ne!(repair.source, source, "{source:?} with {error:?}");
            }
        }
    }
}

#[test]
fn a_box_that_holds_a_message_is_offered_as_a_rect_that_keeps_its_colour() {
    let source = "sequenceDiagram\n    box Aqua Team\n        A->>B: hi\n    end";
    let repair = Mermaid::repair(source, "boom").unwrap();
    assert!(
        repair
            .label
            .starts_with("Auto-fix: Convert \"box...end\" blocks")
    );
    assert!(repair.source.contains("rect Aqua"), "{}", repair.source);
    assert!(repair.source.contains("A->>B: hi"), "{}", repair.source);
    // The title is kept, as a comment, and no `box` line is left.
    assert!(repair.source.contains("%% box: Team"), "{}", repair.source);
    assert!(!repair.source.contains("\n    box "), "{}", repair.source);
}

#[test]
fn no_fix_is_offered_where_mermaid_said_nothing() {
    assert_eq!(Mermaid::repair("graph TD\n    A --> B", UNSAID), None);
}

#[test]
fn the_examples_are_mains_six() {
    let labels: Vec<_> = Mermaid::EXAMPLES.iter().map(|one| one.label).collect();
    assert_eq!(
        labels,
        ["Flowchart", "Sequence", "Class", "State", "Gantt", "Pie"]
    );
}

#[test]
fn the_files_are_named_as_mains_and_the_svg_one_is_the_diagram_itself() {
    let named: Vec<_> = Mermaid::FILES
        .iter()
        .map(|file| (file.label, file.filename, file.mime_type))
        .collect();
    assert_eq!(
        named,
        [
            ("SVG", "mermaid-diagram.svg", "image/svg+xml"),
            ("PNG", "mermaid-diagram.png", "image/png"),
        ]
    );
    let markup = now(sanitize_diagram("", "")).unwrap();
    assert_eq!(now(files::svg(markup.clone())), Ok(Vec::new()));
    // The host has no canvas, and an empty diagram is no SVG.
    assert_eq!(now(files::png(markup)), Err("Invalid SVG".to_owned()));
}
