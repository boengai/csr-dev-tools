//! What the expression row draws and does, what the output makes of an answer,
//! and what an older saved value becomes.

use std::cell::Cell;
use std::future::{Future, ready};
use std::task::{Context, Poll, Waker};

use dioxus::prelude::*;
use persist::MemoryStore;

use super::super::choice::tests::{Drawn, drawn, of};
use super::super::controls::Controls;
use super::super::late::use_late_error;
use super::super::run::{Transform, use_transform};
use super::controls::load;
use super::output::{Answered, Ask, Run, ask, query_output};
use super::*;
use crate::components::code_field::tests::settle;
use crate::test_support::click::{click, click_listeners, with_clicks};
use crate::test_support::templates::Templates;

thread_local! {
    static CLOSED: Cell<u32> = const { Cell::new(0) };
}

/// Answers a row naming what it was asked, no row for `nothing`, and an error
/// for `bad`.
struct Echo;

impl Queried for Echo {
    const QUERY: Query = Query {
        label: "Expression",
        name: "expression",
        placeholder: "$.a",
        initial: "$",
        sample: SourceButton {
            label: "Load sample",
            source: || Some("[1]".to_owned()),
        },
        cheatsheet_label: "Cheatsheet",
        cheatsheet: &[("$.*", "All children")],
    };

    const OLDER_KEY: StorageKey = StorageKey::JSON_DIFF;

    fn answer(source: String, expression: String) -> impl Future<Output = Result<Answer, String>> {
        ready(match expression.as_str() {
            "bad" => Err("no such thing".to_owned()),
            "nothing" => Ok(Answer {
                rows: Rc::from([]),
                copy_all: String::new(),
            }),
            _ => Ok(Answer {
                rows: Rc::from([Field::new(expression, source)]),
                copy_all: "all".to_owned(),
            }),
        })
    }

    fn closed() {
        CLOSED.with(|closed| closed.set(closed.get() + 1));
    }
}

const ROW: QueryRow = QueryRow {
    query: Echo::QUERY,
    closed: OnClose(Echo::closed),
    result_label: "Matches",
};

fn props() -> TransformerQueryShellProps {
    TransformerQueryShellProps {
        title: "T".to_owned(),
        description: None,
        trigger_label: "Go",
        source_label: "S".to_owned(),
        source_placeholder: String::new(),
        result_label: "Matches",
        result_placeholder: "Nothing yet".to_owned(),
    }
}

fn pipeline() -> Transform {
    use_transform(Compute::ChosenFields(request), ROW.query.initial, None)
}

#[test]
fn the_pipeline_hands_the_output_the_expression_and_the_source() {
    assert_eq!(request("[1]", "$.a"), Ok(vec![Field::new("$.a", "[1]")]));
}

#[test]
fn the_field_opens_on_the_initial_expression_and_the_output_keeps_its_name() {
    assert_eq!(ROW.initial(), "$");
    assert_eq!(ROW.label("$.a"), "Matches");
    let tool = query_tool::<Echo>(props());
    assert_eq!(
        tool.controls.as_ref().map(|row| row.get().initial()),
        Some("$".to_owned())
    );
    assert!(tool == tool.clone());
}

fn row_drawn() -> Drawn {
    drawn(
        VirtualDom::new(|| {
            let transform = pipeline();
            ROW.draw(transform)
        })
        .rebuild_to_vec()
        .edits,
    )
}

#[test]
fn the_row_holds_the_expression_load_sample_and_a_closed_cheatsheet() {
    let (attributes, texts) = row_drawn();
    assert_eq!(of(&attributes, "name"), ["expression"]);
    assert_eq!(of(&attributes, "value"), ["$"]);
    assert_eq!(of(&attributes, "aria-expanded"), ["false"]);
    assert!(texts.contains(&"Load sample".to_owned()), "{texts:?}");
    assert!(!texts.contains(&"All children".to_owned()), "{texts:?}");
}

/// The cheatsheet's button opens the table, and a press of an expression in it
/// puts it in the field.
#[test]
fn a_press_of_an_expression_puts_it_in_the_field() {
    thread_local! {
        static TYPED: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) };
    }
    with_clicks(|| {
        let mut dom = VirtualDom::new(|| {
            let transform = pipeline();
            TYPED.with(|typed| *typed.borrow_mut() = transform.choice());
            rsx! {
                {ROW.draw(transform)}
                p { "{transform.choice()}" }
            }
        });
        // The listeners are set from the last element to the first.
        let [disclosure, _load_sample] = click_listeners(&mut dom)[..] else {
            panic!("Load sample and the cheatsheet");
        };
        let opened = click(&mut dom, disclosure);
        let expression = opened
            .iter()
            .find_map(|edit| match edit {
                dioxus::core::Mutation::NewEventListener { name, id } if name == "click" => {
                    Some(*id)
                }
                _ => None,
            })
            .expect("the expression's button");
        click(&mut dom, expression);
        TYPED.with(|typed| assert_eq!(*typed.borrow(), "$.*"));
    });
}

#[test]
fn load_sample_replaces_the_source() {
    let mut dom = VirtualDom::new(|| {
        let transform = pipeline();
        load(transform, Echo::QUERY.sample);
        assert_eq!(transform.source(), "[1]");
        assert_eq!(
            transform.output().unwrap().as_ref(),
            [Field::new("$", "[1]")]
        );
        rsx! {}
    });
    dom.rebuild_in_place();
}

#[test]
fn the_tool_is_told_when_it_closes() {
    let before = CLOSED.with(Cell::get);
    let mut dom = VirtualDom::new(|| {
        let transform = pipeline();
        ROW.draw(transform)
    });
    dom.rebuild_in_place();
    assert_eq!(CLOSED.with(Cell::get), before, "not while it is open");
    drop(dom);
    assert_eq!(CLOSED.with(Cell::get), before + 1);
}

/// The text the output writes once the answer is in, and what the shell's slot
/// then says, written after it as `slot:…`.
fn written_for(expression: &'static str) -> Vec<String> {
    let mut dom = VirtualDom::new_with_props(
        |expression: &'static str| {
            let late = use_late_error();
            rsx! {
                p { "slot:{late:?}" }
                Answered {
                    label: "Matches",
                    placeholder: "Nothing yet",
                    ask: Ask(ask::<Echo>),
                    run: Run(Rc::from([Field::new(expression, "[1]")])),
                }
            }
        },
        expression,
    );
    let mut written = Templates::default();
    dom.rebuild(&mut written);
    let mut context = Context::from_waker(Waker::noop());
    for _ in 0..4 {
        dom.render_immediate(&mut written);
        // Pending when it has nothing left to do, which is as good as ready here.
        match std::pin::pin!(dom.wait_for_work()).poll(&mut context) {
            Poll::Ready(()) | Poll::Pending => {}
        }
    }
    written.written
}

#[test]
fn an_answers_rows_show_under_a_copy_for_all_of_them() {
    let written = written_for("$.a");
    assert!(written.contains(&"$.a".to_owned()), "{written:?}");
    assert!(written.contains(&"[1]".to_owned()), "{written:?}");
    assert!(!written.iter().any(|text| text.contains("slot:Some")));
}

#[test]
fn an_error_goes_to_the_status_slot_over_the_placeholder() {
    let written = written_for("bad");
    assert!(
        written.contains(&"slot:Some(\"no such thing\")".to_owned()),
        "{written:?}"
    );
    assert!(written.contains(&"Nothing yet".to_owned()), "{written:?}");
}

/// A blank source asks the Tool nothing.
#[test]
fn without_a_request_there_is_the_placeholder_and_no_copy() {
    let (attributes, texts) = drawn(
        VirtualDom::new(|| query_output::<Echo>("Matches", "Nothing yet", &Rc::from([])))
            .rebuild_to_vec()
            .edits,
    );
    assert!(texts.contains(&"Nothing yet".to_owned()), "{texts:?}");
    assert_eq!(of(&attributes, "aria-label"), ["Matches"], "no Copy");
}

#[test]
fn an_answer_with_no_rows_shows_the_placeholder_and_no_copy() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            Answered {
                label: "Matches",
                placeholder: "Nothing yet",
                ask: Ask(ask::<Echo>),
                run: Run(Rc::from([Field::new("nothing", "[1]")])),
            }
        }
    });
    let mut edits = dom.rebuild_to_vec().edits;
    edits.extend(settle(&mut dom));
    let (attributes, _) = drawn(edits);
    assert!(
        !of(&attributes, "aria-label")
            .iter()
            .any(|label| label.starts_with("Copy")),
        "{attributes:?}"
    );
}

#[test]
fn an_older_bag_is_moved_to_the_key() {
    let store = MemoryStore::default();
    persist::Store::set(
        &store,
        "csr-dev-tools-json-diff",
        r#"{"expression":"$.a","jsonInput":"[1]"}"#,
    )
    .unwrap();
    OlderBag::<Echo>::run(&store, "new");
    assert_eq!(
        store.snapshot().into_iter().collect::<Vec<_>>(),
        [(
            "new".to_owned(),
            r#"{"expression":"$.a","source":"[1]"}"#.to_owned()
        )]
    );
}

/// A run over the same text asks again: after a bridge that did not load, a
/// press that changes nothing tries it once more.
#[test]
fn a_run_over_the_same_text_is_another_question() {
    let rows: Rc<[Field]> = Rc::from([Field::new("$", "[1]")]);
    let again: Rc<[Field]> = Rc::from([Field::new("$", "[1]")]);
    assert!(Run(Rc::clone(&rows)) == Run(Rc::clone(&rows)), "a redraw");
    assert!(Run(rows) != Run(again), "a new run");
}
