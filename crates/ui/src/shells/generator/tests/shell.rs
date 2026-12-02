//! The shell as a person uses it: opening runs the Tool once, Generate runs it
//! again, an option runs it and is saved, and a rejection is in the status slot.

use dioxus::core::Mutation;

use super::super::GeneratorShell;
use super::*;
use crate::components::code_field::tests::settle;
use crate::frame::presentation::ToolPresentation;
use crate::test_support::click::{click, click_listeners, with_clicks};

fn app() -> Element {
    let register_reset = use_callback(|_: Option<EventHandler<()>>| {});
    use_context_provider(|| ToolPresentation::Page { register_reset });
    rsx! {
        GeneratorShell::<Bag> { tool: tool(), open: open_test as Open }
    }
}

fn texts(edits: Vec<Mutation>) -> Vec<String> {
    edits
        .into_iter()
        .filter_map(|edit| match edit {
            Mutation::CreateTextNode { value, .. } | Mutation::SetText { value, .. } => Some(value),
            _ => None,
        })
        .collect()
}

/// The shell draws the option's button, Generate and the Copy of the label,
/// each with a click listener. Pressing all three is one run for the option
/// and one for Generate: the Copy runs nothing.
#[test]
fn opening_runs_the_tool_once_and_then_generate_and_an_option_run_it_again() {
    let store = saved("{}");
    let mut dom = VirtualDom::new(app);
    let listeners = click_listeners(&mut dom);
    assert_eq!(listeners.len(), 3, "the shell draws three buttons");
    assert_eq!(RUNS.with(Cell::get), 0, "the first render generated");
    let opened = texts(settle(&mut dom));
    assert_eq!(RUNS.with(Cell::get), 1, "opening runs the Tool once");
    assert!(opened.contains(&"Words (2)".to_owned()), "{opened:?}");
    assert_eq!(store.snapshot()[KEY], "{}", "opening wrote something");
    with_clicks(|| {
        for id in listeners {
            click(&mut dom, id);
        }
    });
    assert_eq!(
        RUNS.with(Cell::get),
        3,
        "Generate and an option each run it"
    );
    assert_eq!(store.snapshot()[KEY], r#"{"shout":true,"times":2}"#);
}

#[test]
fn a_rejection_is_in_the_status_slot_and_the_output_has_no_rows() {
    saved(r#"{"times":0}"#);
    let mut dom = VirtualDom::new(app);
    click_listeners(&mut dom);
    let shown = texts(settle(&mut dom));
    assert!(
        shown.contains(&"Say it at least once".to_owned()),
        "{shown:?}"
    );
    assert!(
        !shown.iter().any(|text| text.starts_with("Words (")),
        "a rejection left rows: {shown:?}"
    );
}
