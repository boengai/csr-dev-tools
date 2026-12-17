//! The `live` run with a `text` output: opening runs the Tool once, an option
//! runs it and is saved, and there is no Generate button or key.

use dioxus::core::Mutation;

use super::super::live::LiveTextShell;
use super::super::props::{LiveTextProps, TextOutput};
use super::*;
use crate::components::code_field::tests::settle;
use crate::frame::presentation::ToolPresentation;
use crate::test_support::click::{click, click_listeners, with_clicks};

/// `hi` or `HI`, `times` times in a line. None at all is an error, as a
/// Tool's bad option is.
fn line(bag: &Bag) -> Result<String, String> {
    RUNS.with(|runs| runs.set(runs.get() + 1));
    if bag.times == 0 {
        return Err("Say it at least once".to_owned());
    }
    let word = if bag.shout { "HI" } else { "hi" };
    Ok(vec![word; bag.times as usize].join(" "))
}

fn live_tool() -> LiveTextProps<Bag> {
    LiveTextProps {
        title: "Say".to_owned(),
        description: None,
        trigger_label: "Say",
        storage_key: StorageKey::PASSWORD_GENERATOR,
        options: draw,
        generate: line,
        output: TextOutput {
            label: "Line",
            placeholder: "Pick a count to say it",
        },
    }
}

fn app() -> Element {
    let register_reset = use_callback(|_: Option<EventHandler<()>>| {});
    use_context_provider(|| ToolPresentation::Page { register_reset });
    rsx! {
        LiveTextShell::<Bag> { tool: live_tool(), open: open_test as Open }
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

/// The shell draws the option's button and the Copy of the label, each with a
/// click listener, and no Generate. Opening is one run, and pressing the option
/// is one more, saved as it is set: the Copy runs nothing.
#[test]
fn opening_runs_the_tool_once_and_an_option_runs_it_again_with_no_generate_button() {
    let store = saved("{}");
    let mut dom = VirtualDom::new(app);
    let listeners = click_listeners(&mut dom);
    assert_eq!(
        listeners.len(),
        2,
        "the shell draws a button besides the option's"
    );
    assert_eq!(RUNS.with(Cell::get), 0, "the first render generated");
    let opened = texts(settle(&mut dom));
    assert_eq!(RUNS.with(Cell::get), 1, "opening runs the Tool once");
    assert!(opened.contains(&"hi hi".to_owned()), "{opened:?}");
    assert_eq!(store.snapshot()[KEY], "{}", "opening wrote something");
    with_clicks(|| {
        for id in listeners {
            click(&mut dom, id);
        }
    });
    assert_eq!(
        RUNS.with(Cell::get),
        2,
        "the option runs it, the Copy does not"
    );
    assert_eq!(store.snapshot()[KEY], r#"{"shout":true,"times":2}"#);
}

#[test]
fn a_rejection_is_in_the_status_slot_and_the_output_has_no_text() {
    saved(r#"{"times":0}"#);
    let mut dom = VirtualDom::new(app);
    click_listeners(&mut dom);
    let shown = texts(settle(&mut dom));
    assert!(
        shown.contains(&"Say it at least once".to_owned()),
        "{shown:?}"
    );
    assert!(
        !shown.iter().any(|text| text.contains("hi")),
        "a rejection left text: {shown:?}"
    );
}

/// Where the test component leaves its `Generator`.
#[derive(Clone, Default)]
struct Kept(Rc<Cell<Option<Generator<Bag, String>>>>);

/// The Tool's text is one value: the pipeline keeps it whole, and closing drops
/// it.
#[test]
fn the_pipeline_keeps_the_text_and_closing_drops_it() {
    let store = saved(r#"{"shout":true,"times":3}"#);
    let kept = Kept::default();
    let mut dom = VirtualDom::new(|| {
        let generator = use_generator(
            line as fn(&Bag) -> Result<String, String>,
            StorageKey::PASSWORD_GENERATOR,
            open_test as Open,
        );
        use_context::<Kept>().0.set(Some(generator));
        rsx! {}
    })
    .with_root_context(kept.clone());
    dom.rebuild_in_place();
    let mut generator = kept.0.get().unwrap();
    dom.in_runtime(|| {
        generator.generate();
        assert_eq!(generator.output(), Some(Ok(Rc::new("HI HI HI".to_owned()))));
        generator.clear();
        assert_eq!(generator.output(), None);
    });
    assert_eq!(store.snapshot()[KEY], r#"{"shout":true,"times":3}"#);
}
