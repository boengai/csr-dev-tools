//! Pressing the button the shell draws, through the shell: the click reaches
//! the Tool's source, and its text is the source the rows are computed from.

use std::cell::Cell;

use dioxus::core::Mutation;

use super::*;
use crate::frame::presentation::ToolPresentation;
use crate::test_support::click::{click, click_listeners, with_clicks};

thread_local! {
    static GIVEN: Cell<u32> = const { Cell::new(0) };
}

#[expect(
    clippy::unnecessary_wraps,
    reason = "a SourceButton's source is a function of this type"
)]
fn given() -> Option<String> {
    GIVEN.with(|given| given.set(given.get() + 1));
    Some("from the button".to_owned())
}

fn app() -> Element {
    let register_reset = use_callback(|_: Option<EventHandler<()>>| {});
    use_context_provider(|| ToolPresentation::Page { register_reset });
    let tool = Tool::from(TransformerShellProps {
        title: "T".to_owned(),
        description: None,
        trigger_label: "Go",
        source_label: "S".to_owned(),
        source_placeholder: String::new(),
        result_label: "R".to_owned(),
        result_placeholder: String::new(),
        compute: |source| Ok(vec![Field::new("Source", source)]),
    })
    .with_source_button(SourceButton {
        label: "Give",
        source: given,
    });
    rsx! {
        TransformerShell { tool, source: text_source as Source, storage: None }
    }
}

#[test]
fn a_press_gives_the_source_and_shows_its_rows() {
    let mut dom = VirtualDom::new(app);
    let listeners = click_listeners(&mut dom);
    assert!(!listeners.is_empty(), "the shell draws no button");
    // The shell's buttons are the Tool's own, the trigger's and the
    // frame's. The one the Tool gave is the one that calls `given`; the
    // others only clear or run what is there.
    let mut texts = Vec::new();
    with_clicks(|| {
        for id in listeners {
            texts.extend(
                click(&mut dom, id)
                    .into_iter()
                    .filter_map(|edit| match edit {
                        Mutation::CreateTextNode { value, .. }
                        | Mutation::SetText { value, .. } => Some(value),
                        _ => None,
                    }),
            );
            if GIVEN.with(Cell::get) > 0 {
                break;
            }
        }
    });
    assert_eq!(
        GIVEN.with(Cell::get),
        1,
        "no button asked the Tool for a source"
    );
    assert!(
        texts.iter().any(|text| text == "from the button"),
        "the rows were not computed from the given source: {texts:?}"
    );
}
