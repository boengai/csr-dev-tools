//! The `live` run with a `fields` output: opening runs the Tool once, an
//! option runs it and is saved, the rows are drawn with a Copy each unless a
//! row has none, and there is no Generate button or key.

use dioxus::core::{AttributeValue, Mutation};

use super::super::fields::fields_output;
use super::super::live::LiveFieldsShell;
use super::super::props::{FieldsOutput, LiveFieldsProps};
use super::*;
use crate::components::code_field::tests::settle;
use crate::components::field_list::Field;
use crate::frame::presentation::ToolPresentation;
use crate::test_support::click::{click, click_listeners, with_clicks};

const OUTPUT: FieldsOutput = FieldsOutput {
    label: "Line",
    placeholder: "Pick a count to say it",
};

/// A line that copies and a note that does not. None at all is an error, as a
/// Tool's bad option is.
fn rows(bag: &Bag) -> Result<Rc<[Field]>, String> {
    RUNS.with(|runs| runs.set(runs.get() + 1));
    if bag.times == 0 {
        return Err("Say it at least once".to_owned());
    }
    let word = if bag.shout { "HI" } else { "hi" };
    Ok(Rc::from([
        Field::new("Line", vec![word; bag.times as usize].join(" ")),
        Field::new("Note", "read only").without_copy(),
    ]))
}

fn live_tool() -> LiveFieldsProps<Bag> {
    LiveFieldsProps {
        title: "Say".to_owned(),
        description: None,
        trigger_label: "Say",
        storage_key: StorageKey::PASSWORD_GENERATOR,
        options: draw,
        generate: rows,
        output: OUTPUT,
    }
}

fn app() -> Element {
    let register_reset = use_callback(|_: Option<EventHandler<()>>| {});
    use_context_provider(|| ToolPresentation::Page { register_reset });
    rsx! {
        LiveFieldsShell::<Bag> { tool: live_tool(), open: open_test as Open }
    }
}

fn texts(edits: &[Mutation]) -> Vec<String> {
    edits
        .iter()
        .filter_map(|edit| match edit {
            Mutation::CreateTextNode { value, .. } | Mutation::SetText { value, .. } => {
                Some(value.clone())
            }
            _ => None,
        })
        .collect()
}

fn attribute(edits: &[Mutation], name: &str) -> Vec<String> {
    edits
        .iter()
        .filter_map(|edit| match edit {
            Mutation::SetAttribute {
                name: set,
                value: AttributeValue::Text(text),
                ..
            } if *set == name => Some(text.clone()),
            _ => None,
        })
        .collect()
}

fn drawn(fields: &'static [(&'static str, bool)]) -> Vec<Mutation> {
    VirtualDom::new_with_props(
        |fields: &'static [(&'static str, bool)]| {
            let fields: Rc<[Field]> = fields
                .iter()
                .map(|&(label, copy)| {
                    let field = Field::new(label, "value");
                    if copy { field } else { field.without_copy() }
                })
                .collect();
            fields_output(OUTPUT.label, OUTPUT.placeholder, &fields)
        },
        fields,
    )
    .rebuild_to_vec()
    .edits
}

/// Before it runs, the shell draws the option's button and nothing else with a
/// click listener: no Generate. Opening is one run, which draws the Copy of
/// the one row that has one, and pressing the option is one more, saved as it
/// is set.
#[test]
fn opening_runs_the_tool_once_and_an_option_runs_it_again_with_no_generate_button() {
    let store = saved("{}");
    let mut dom = VirtualDom::new(app);
    let listeners = click_listeners(&mut dom);
    assert_eq!(listeners.len(), 1, "the option, and no Generate");
    assert_eq!(RUNS.with(Cell::get), 0, "the first render generated");
    let edits = settle(&mut dom);
    let opened = texts(&edits);
    assert_eq!(
        attribute(&edits, "aria-label"),
        ["Copy Line to clipboard"],
        "only the Line row has a Copy"
    );
    assert_eq!(RUNS.with(Cell::get), 1, "opening runs the Tool once");
    for text in ["hi hi", "read only", "Line", "Note"] {
        assert!(opened.contains(&text.to_owned()), "{text}: {opened:?}");
    }
    assert_eq!(store.snapshot()[KEY], "{}", "opening wrote something");
    with_clicks(|| {
        for id in listeners {
            click(&mut dom, id);
        }
    });
    assert_eq!(RUNS.with(Cell::get), 2, "the option runs it again");
    assert_eq!(store.snapshot()[KEY], r#"{"shout":true,"times":2}"#);
}

#[test]
fn a_rejection_is_in_the_status_slot_and_the_output_has_no_rows() {
    saved(r#"{"times":0}"#);
    let mut dom = VirtualDom::new(app);
    click_listeners(&mut dom);
    let shown = texts(&settle(&mut dom));
    assert!(
        shown.contains(&"Say it at least once".to_owned()),
        "{shown:?}"
    );
    assert!(
        !shown.iter().any(|text| text.contains("hi")),
        "a rejection left rows: {shown:?}"
    );
}

/// The region is named for the page (the journeys find it by that), and is
/// marked while it has rows, as the contract suite reads.
#[test]
fn the_region_is_named_and_marked_while_it_has_rows() {
    let with = drawn(&[("Cron expression", true)]);
    assert_eq!(
        attribute(&with, "aria-label"),
        ["Line", "Copy Cron expression to clipboard"]
    );
    assert_eq!(attribute(&with, "data-has-value"), [""]);
    let without = drawn(&[]);
    assert_eq!(attribute(&without, "aria-label"), ["Line"]);
    assert_eq!(attribute(&without, "data-has-value"), Vec::<String>::new());
    assert_eq!(texts(&without), ["Pick a count to say it"]);
}

/// A row opts out of its Copy.
#[test]
fn a_row_without_a_copy_has_none() {
    let edits = drawn(&[("Copied", true), ("Read", false)]);
    assert_eq!(
        attribute(&edits, "aria-label"),
        ["Line", "Copy Copied to clipboard"]
    );
}
