//! What the Tool asks its engine and makes of the answer, and what it saves.
//! The engine's own cases are the bridge's specs.

use std::cell::RefCell;
use std::collections::VecDeque;
use std::future::{Future, ready};
use std::pin::pin;
use std::task::{Context, Poll, Waker};

use bridges::BridgeError;
use bridges::jsonpath::Match;
use logic_jsonpath::Refused;
use ui::components::field_list::Field;

use super::*;
use crate::evaluate::{Engine, answer};

/// Answers in turn, and keeps what it was asked.
#[derive(Default)]
struct Stand {
    answers: RefCell<VecDeque<Result<Vec<Match>, BridgeError>>>,
    asked: RefCell<Vec<(String, String)>>,
}

impl Stand {
    fn with(answers: impl IntoIterator<Item = Result<Vec<Match>, BridgeError>>) -> Self {
        Self {
            answers: RefCell::new(answers.into_iter().collect()),
            asked: RefCell::default(),
        }
    }

    fn asked(&self) -> Vec<(String, String)> {
        self.asked.take()
    }
}

impl Engine for Stand {
    async fn evaluate(&self, document: &str, path: &str) -> Result<Vec<Match>, BridgeError> {
        self.asked
            .borrow_mut()
            .push((document.to_owned(), path.to_owned()));
        let next = self.answers.borrow_mut().pop_front().unwrap();
        ready(next).await
    }
}

/// A stand-in's future never waits, so one poll finishes it.
fn now<T>(future: impl Future<Output = T>) -> T {
    let mut context = Context::from_waker(Waker::noop());
    match pin!(future).poll(&mut context) {
        Poll::Ready(value) => value,
        Poll::Pending => panic!("a stand-in never waits"),
    }
}

fn engine_error(message: &str) -> Result<Vec<Match>, BridgeError> {
    Err(BridgeError::Engine(message.to_owned()))
}

fn pair(document: &str, path: &str) -> (String, String) {
    (document.to_owned(), path.to_owned())
}

#[test]
fn the_document_and_the_expression_reach_the_engine_as_typed() {
    let stand = Stand::with([Ok(vec![Match {
        path: "$['a']".to_owned(),
        value_json: Some("1".to_owned()),
    }])]);
    let shown = now(answer(&stand, &RefCell::default(), " {\"a\":1} ", " $.a ")).unwrap();
    assert_eq!(stand.asked(), [pair(" {\"a\":1} ", " $.a ")]);
    assert_eq!(shown.rows.as_ref(), [Field::new("$['a']", "1")]);
    assert_eq!(shown.copy_all, "[\n  1\n]");
}

/// The "No matches" row names the expression trimmed as JavaScript trims it,
/// and has no Copy.
#[test]
fn no_match_is_a_row_without_a_copy() {
    let stand = Stand::with([Ok(Vec::new())]);
    let shown = now(answer(&stand, &RefCell::default(), "{}", "\u{feff} $.b\n")).unwrap();
    assert_eq!(
        shown.rows.as_ref(),
        [Field::new("No matches", "$.b matched nothing in this JSON").without_copy()]
    );
    assert_eq!(shown.copy_all, "");
}

#[test]
fn a_blank_expression_is_the_empty_state() {
    let stand = Stand::with([Ok(Vec::new())]);
    let shown = now(answer(&stand, &RefCell::default(), "{}", " \u{feff} ")).unwrap();
    assert!(shown.rows.is_empty());
}

/// `main`'s "caches failures too": a document the engine refused is not asked
/// about again while it is the same.
#[test]
fn a_refused_document_is_not_parsed_again() {
    let refused = RefCell::<Refused>::default();
    let stand = Stand::with([engine_error("bad JSON"), engine_error("bad JSON")]);
    for expression in ["$.a", "$.ab", "$.abc"] {
        assert_eq!(
            now(answer(&stand, &refused, "{", expression)),
            Err("bad JSON".to_owned())
        );
    }
    assert_eq!(stand.asked(), [pair("{", "$.a"), pair("{", "")]);
}

/// A path the engine refuses over a document that parses is asked each time.
#[test]
fn a_refused_expression_is_not_kept() {
    let refused = RefCell::<Refused>::default();
    let stand = Stand::with([engine_error("bad path"), Ok(Vec::new()), Ok(Vec::new())]);
    assert_eq!(
        now(answer(&stand, &refused, "{}", "$[?(")),
        Err("bad path".to_owned())
    );
    assert!(now(answer(&stand, &refused, "{}", "$.a")).is_ok());
    assert_eq!(
        stand.asked(),
        [pair("{}", "$[?("), pair("{}", ""), pair("{}", "$.a")]
    );
}

/// A document that parses drops the failure, so the one before is parsed again
/// when it comes back, as `main`'s cache holds only the last.
#[test]
fn another_document_drops_the_kept_failure() {
    let refused = RefCell::<Refused>::default();
    let stand = Stand::with([
        engine_error("bad"),
        engine_error("bad"),
        Ok(Vec::new()),
        engine_error("bad"),
        engine_error("bad"),
    ]);
    for document in ["{", "{}", "{"] {
        drop(now(answer(&stand, &refused, document, "$")));
    }
    assert_eq!(stand.asked().len(), 5);
}

/// A bridge that did not load says nothing of the document, and the next
/// question tries again.
#[test]
fn a_bridge_that_did_not_load_is_asked_again() {
    let refused = RefCell::<Refused>::default();
    let load = || Err(BridgeError::Load("offline".to_owned()));
    let stand = Stand::with([load(), load()]);
    for _ in 0..2 {
        assert_eq!(
            now(answer(&stand, &refused, "{}", "$")),
            Err("offline".to_owned())
        );
    }
    assert_eq!(stand.asked().len(), 2);
}

#[test]
fn the_tool_saves_its_document_and_expression_under_main_s_names() {
    let fields = Fields::of("[1]", "$[0]");
    assert_eq!(
        serde_json::to_string(&fields).unwrap(),
        r#"{"expression":"$[0]","source":"[1]"}"#
    );
    assert_eq!(
        fields.restored(),
        ("[1]".to_owned(), Some("$[0]".to_owned()))
    );
    assert_eq!(
        Fields::default().restored(),
        (String::new(), Some("$.store.book[*].author".to_owned()))
    );
}

#[test]
fn the_older_key_is_the_one_main_moves_from() {
    assert_eq!(
        StorageKey::JSONPATH_EVALUATOR.as_str(),
        "csr-dev-tools-jsonpath-evaluator-v2"
    );
    assert_eq!(
        Evaluator::OLDER_KEY.as_str(),
        "csr-dev-tools-jsonpath-evaluator"
    );
}

#[test]
fn load_sample_gives_the_sample() {
    assert_eq!(
        (Evaluator::QUERY.sample.source)(),
        Some(logic_jsonpath::SAMPLE.to_owned())
    );
}
