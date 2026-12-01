//! The source button the shell draws for a Tool that has one.

use super::*;
use crate::shells::transformer::source_button::source_button_control;

#[expect(
    clippy::unnecessary_wraps,
    reason = "a SourceButton's source is a function of this type"
)]
fn some_ua() -> Option<String> {
    Some("agent".to_owned())
}

const USE_MINE: SourceButton = SourceButton {
    label: "Use my UA",
    source: some_ua,
};

#[test]
fn the_source_button_is_one_button_in_a_row() {
    let tags = tags(|| {
        let on_press = use_callback(|()| {});
        source_button_control(&USE_MINE, on_press)
    });
    // The button is a component, so its own tags come after the row's.
    assert_eq!(tags[..2], ["div", "button"]);
    assert_eq!(tags.iter().filter(|tag| **tag == "button").count(), 1);
}

#[test]
fn the_source_button_says_its_label() {
    let edits = VirtualDom::new(|| {
        let on_press = use_callback(|()| {});
        source_button_control(&USE_MINE, on_press)
    })
    .rebuild_to_vec()
    .edits;
    let texts: Vec<String> = edits
        .into_iter()
        .filter_map(|edit| match edit {
            dioxus::core::Mutation::CreateTextNode { value, .. } => Some(value),
            _ => None,
        })
        .collect();
    assert_eq!(texts, ["Use my UA"]);
}

/// A Tool with a button is not a Tool without one, so the shell redraws.
#[test]
fn a_tool_with_a_source_button_differs_from_one_without() {
    let props = || TransformerProps::<Text> {
        title: "T".to_owned(),
        description: None,
        trigger_label: "Go",
        source_label: "S".to_owned(),
        source_placeholder: String::new(),
        result_label: "R".to_owned(),
        result_placeholder: String::new(),
        compute: |source| Ok(source.to_owned()),
    };
    let plain = Tool::from(props());
    assert!(plain.source_button.is_none());
    let with = Tool::from(props()).with_source_button(USE_MINE);
    assert!(with.source_button.is_some());
    assert!(plain != with);
    assert!(with == Tool::from(props()).with_source_button(USE_MINE));
    assert!(
        with != Tool::from(props()).with_source_button(SourceButton {
            label: "Other",
            ..USE_MINE
        })
    );
}
