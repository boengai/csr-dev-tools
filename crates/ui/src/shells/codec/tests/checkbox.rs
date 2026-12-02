//! The controls row with a checkbox: its state reaches the conversion as text,
//! and what the shell draws for it.

use dioxus::core::{AttributeValue, Mutation};

use super::super::controls::Controls;
use super::super::{
    CHECKED, CodecCheckbox, CodecCheckboxProps, CodecShell, ConvertWith, UNCHECKED,
};
use super::controls::{CHOSEN, mount_chosen, names, texts};
use super::*;
use crate::frame::presentation::ToolPresentation;
use crate::primitives::checkbox::tests::events::{listeners, send};

static BOX: CodecCheckbox = CodecCheckbox {
    label: "Strict",
    id: "strict-box",
    initial: false,
    only_in: Some("down"),
};

fn box_tool() -> CodecCheckboxProps {
    CodecCheckboxProps {
        description: None,
        mode_key: StorageKey::URL_ENCODER_MODE,
        modes: CHOSEN,
        checkbox: &BOX,
    }
}

fn box_app() -> Element {
    let register_reset = use_callback(|_: Option<EventHandler<()>>| {});
    use_context_provider(|| ToolPresentation::Page { register_reset });
    rsx! {
        CodecShell::<ConvertWith> {
            tool: box_tool().tool(),
            open: open_test as Open,
            controls: Controls(&BOX),
        }
    }
}

#[test]
fn a_checkbox_starts_on_its_initial_state_and_hands_the_conversion_its_text() {
    assert_eq!(Controls(&BOX).initial(), UNCHECKED);
    let on = Controls(Box::leak(Box::new(CodecCheckbox {
        initial: true,
        ..BOX
    })));
    assert_eq!(on.initial(), CHECKED);
    assert_ne!(CHECKED, UNCHECKED);
}

#[test]
fn a_checkbox_runs_the_source_again_at_once_and_is_kept_over_a_switch() {
    saved(&[(SOURCE_KEYS[1], r#""Down!""#)]);
    let (vdom, mut codec) = mount_chosen();
    vdom.in_runtime(|| {
        codec.switch(1);
        assert_eq!(codec.output(), Ok(Rc::from("down!")));
        codec.choose(CHECKED.to_owned());
        assert_eq!(codec.control(), CHECKED);
        assert_eq!(codec.output(), Err("no bangs when strict".to_owned()));
        codec.switch(0);
        assert_eq!(codec.control(), CHECKED);
    });
}

#[test]
fn the_checkbox_is_a_box_in_a_label_that_names_it_and_shows_its_state() {
    saved(&[(MODE_KEY, r#""down""#)]);
    let edits = VirtualDom::new(box_app).rebuild_to_vec().edits;
    assert!(
        texts(&edits).contains(&"Strict".to_owned()),
        "{:?}",
        texts(&edits)
    );
    assert!(names(&edits, "for").contains(&"strict-box".to_owned()));
    assert!(names(&edits, "id").contains(&"strict-box".to_owned()));
    let checked = edits.iter().any(|edit| {
        matches!(
            edit,
            Mutation::SetAttribute {
                name: "checked",
                value: AttributeValue::Bool(false),
                ..
            }
        )
    });
    assert!(checked, "an unchecked box says so");
}

#[test]
fn the_checkbox_is_not_drawn_in_a_mode_it_is_not_for() {
    saved(&[(MODE_KEY, r#""up""#)]);
    let edits = VirtualDom::new(box_app).rebuild_to_vec().edits;
    assert!(!names(&edits, "id").contains(&"strict-box".to_owned()));
}

/// What the box does when the visitor clicks it: its change reaches the
/// conversion as `CHECKED` and `UNCHECKED`, and runs the source at once.
#[test]
fn a_click_on_the_box_runs_the_source_under_its_state_and_back() {
    saved(&[(MODE_KEY, r#""down""#), (SOURCE_KEYS[1], r#""Down!""#)]);
    let mut dom = VirtualDom::new(box_app);
    let boxes = listeners(&mut dom, "change");
    assert_eq!(boxes.len(), 1, "one box listens for a change");
    send(&dom, boxes[0], "true");
    let edits = dom.render_immediate_to_vec().edits;
    assert!(
        texts(&edits).contains(&"no bangs when strict".to_owned()),
        "{:?}",
        texts(&edits)
    );
    send(&dom, boxes[0], "false");
    let edits = dom.render_immediate_to_vec().edits;
    assert!(
        texts(&edits).contains(&"down!".to_owned()),
        "{:?}",
        texts(&edits)
    );
}
