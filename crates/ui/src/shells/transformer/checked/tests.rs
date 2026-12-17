//! What the pipeline hands the output, what the output makes of an answer, and
//! that a question the shell no longer wants is dropped: the Tool stops its
//! worker from the drop (#725).

use std::cell::{Cell, RefCell};
use std::future::{Future, pending, ready};

use super::super::late::tests::written_after;
use super::super::late::{use_late_error, use_late_extras};
use super::*;
use crate::components::code_field::tests::settle;

thread_local! {
    static STARTED: Cell<u32> = const { Cell::new(0) };
    static DROPPED: Cell<u32> = const { Cell::new(0) };
}

/// Answers the source and the second input it was asked about, joined, and an
/// error for `bad`.
struct Echo;

impl Checked for Echo {
    const VALID: &'static str = "It is valid";

    fn check(source: String, second: String) -> impl Future<Output = Result<String, String>> {
        ready(if second == "bad" {
            Err("no such thing".to_owned())
        } else {
            Ok(format!("{source}|{second}"))
        })
    }
}

/// Counts the questions it is asked and the ones that are dropped, and never
/// answers: a worker on a schema that does not finish.
struct Hang;

struct Dropped;

impl Drop for Dropped {
    fn drop(&mut self) {
        DROPPED.with(|dropped| dropped.set(dropped.get() + 1));
    }
}

impl Checked for Hang {
    const VALID: &'static str = "never";

    async fn check(_: String, _: String) -> Result<String, String> {
        let _guard = Dropped;
        STARTED.with(|started| started.set(started.get() + 1));
        pending::<()>().await;
        Ok(String::new())
    }
}

fn props() -> TransformerCheckedShellProps {
    TransformerCheckedShellProps {
        title: "T".to_owned(),
        description: None,
        trigger_label: "Go",
        source_label: "Data".to_owned(),
        source_placeholder: String::new(),
        result_label: "Result".to_owned(),
        result_placeholder: "Nothing yet".to_owned(),
        second: SecondSource {
            label: "Schema",
            name: "schema",
            placeholder: "{}",
        },
    }
}

#[test]
fn the_pipeline_hands_the_output_the_second_input_and_the_source() {
    assert_eq!(
        request("[1]", r#"{"type":"array"}"#),
        Ok(vec![Field::new(r#"{"type":"array"}"#, "[1]")])
    );
}

/// While the second input is blank the output is its placeholder, not an error.
#[test]
fn a_blank_second_input_is_not_asked() {
    assert_eq!(request("[1]", ""), Ok(vec![]));
    assert_eq!(request("[1]", " \n\t"), Ok(vec![]));
}

#[test]
fn the_tool_has_a_second_input_and_no_notices_of_its_own() {
    let tool = checked_tool::<Echo>(props());
    assert!(tool.second.is_some());
    assert!(tool.notices.is_none());
    assert!(tool.controls.is_none());
    assert!(tool == tool.clone());
    assert!(Tool::from(props_of_other_kind()) != tool);
}

fn props_of_other_kind() -> super::super::TransformerSecondShellProps {
    super::super::TransformerSecondShellProps {
        title: "T".to_owned(),
        description: None,
        trigger_label: "Go",
        source_label: "Data".to_owned(),
        source_placeholder: String::new(),
        result_label: "Result".to_owned(),
        result_placeholder: "Nothing yet".to_owned(),
        second: props().second,
        notices: |_| Vec::new(),
        compute: |source, second| Ok(format!("{source}{second}")),
    }
}

/// What the output writes once the answer is in, and what the shell's slots then
/// say, written after it as `slot:…` and `notices:…`.
fn written_for<C: Checked>(second: &'static str) -> Vec<String> {
    let dom = VirtualDom::new_with_props(
        |second: &'static str| {
            let late = use_late_error();
            let extras = use_late_extras();
            rsx! {
                p { "slot:{late:?}" }
                p { "notices:{extras.notices:?}" }
                Checking {
                    label: "Result",
                    placeholder: "Nothing yet",
                    ask: Ask(ask::<C>),
                    valid: C::VALID,
                    run: Run(Rc::from([Field::new(second, "[1]")])),
                }
            }
        },
        second,
    );
    written_after(dom)
}

#[test]
fn an_answer_is_the_text_and_says_it_is_valid_in_the_status_slot() {
    let written = written_for::<Echo>("{}");
    assert!(written.contains(&"[1]|{}".to_owned()), "{written:?}");
    assert!(
        written.contains(&"notices:[\"It is valid\"]".to_owned()),
        "{written:?}"
    );
    assert!(written.contains(&"slot:None".to_owned()), "{written:?}");
}

#[test]
fn an_error_goes_to_the_status_slot_and_leaves_the_placeholder() {
    let written = written_for::<Echo>("bad");
    assert!(
        written.contains(&"slot:Some(\"no such thing\")".to_owned()),
        "{written:?}"
    );
    assert!(written.contains(&"Nothing yet".to_owned()), "{written:?}");
    assert!(written.contains(&"notices:[]".to_owned()), "{written:?}");
}

/// Before the answer is in there is no text, no error and no notice.
#[test]
fn a_question_that_is_waiting_says_nothing() {
    let written = written_for::<Hang>("{}");
    assert!(written.contains(&"slot:None".to_owned()), "{written:?}");
    assert!(written.contains(&"notices:[]".to_owned()), "{written:?}");
    assert!(written.contains(&"Nothing yet".to_owned()), "{written:?}");
}

#[test]
fn without_a_request_there_is_the_placeholder_and_the_tool_is_not_asked() {
    let started = STARTED.with(Cell::get);
    let (attributes, texts) = crate::shells::transformer::choice::tests::drawn(
        VirtualDom::new(|| checked_output::<Hang>("Result", "Nothing yet", &Rc::from([])))
            .rebuild_to_vec()
            .edits,
    );
    assert!(texts.contains(&"Nothing yet".to_owned()), "{texts:?}");
    assert_ne!(attributes.len(), 0, "the placeholder is drawn");
    assert_eq!(STARTED.with(Cell::get), started);
}

thread_local! {
    static SECOND: RefCell<Option<Signal<&'static str>>> = const { RefCell::new(None) };
}

fn hanging() -> VirtualDom {
    VirtualDom::new(|| {
        let second = use_signal(|| "a");
        SECOND.with(|slot| *slot.borrow_mut() = Some(second));
        rsx! {
            Checking {
                label: "Result",
                placeholder: "Nothing yet",
                ask: Ask(ask::<Hang>),
                valid: Hang::VALID,
                run: Run(Rc::from([Field::new(second(), "[1]")])),
            }
        }
    })
}

/// The shell drops the question it asked when a newer one comes, so that the
/// Tool's worker is stopped at the edit and not left running behind it.
#[test]
fn a_newer_run_drops_the_question_still_waiting() {
    let (started, dropped) = (STARTED.with(Cell::get), DROPPED.with(Cell::get));
    let mut dom = hanging();
    dom.rebuild_in_place();
    settle(&mut dom);
    assert_eq!(STARTED.with(Cell::get), started + 1);
    assert_eq!(DROPPED.with(Cell::get), dropped, "while it is wanted");
    let mut second = SECOND.with(|slot| slot.borrow().expect("drawn"));
    dom.in_runtime(|| second.set("b"));
    settle(&mut dom);
    assert_eq!(
        STARTED.with(Cell::get),
        started + 2,
        "the newer question is asked"
    );
    assert_eq!(DROPPED.with(Cell::get), dropped + 1, "the older is dropped");
}

/// Closing the Tool takes the output down with it, and the question with that.
#[test]
fn closing_the_tool_drops_the_question_still_waiting() {
    let dropped = DROPPED.with(Cell::get);
    let mut dom = hanging();
    dom.rebuild_in_place();
    settle(&mut dom);
    assert_eq!(DROPPED.with(Cell::get), dropped);
    drop(dom);
    assert_eq!(DROPPED.with(Cell::get), dropped + 1);
}

/// A run over the same text asks again: a worker that did not load gets another
/// try, as a bridge that did not load does.
#[test]
fn a_run_over_the_same_text_is_another_question() {
    let rows: Rc<[Field]> = Rc::from([Field::new("{}", "[1]")]);
    let again: Rc<[Field]> = Rc::from([Field::new("{}", "[1]")]);
    assert!(Run(Rc::clone(&rows)) == Run(Rc::clone(&rows)));
    assert!(Run(rows) != Run(again));
}
