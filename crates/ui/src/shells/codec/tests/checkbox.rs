//! The controls row with a checkbox: its state reaches the conversion as text,
//! and what the shell draws for it.

use dioxus::core::{AttributeValue, Mutation};

use super::super::controls::Controls;
use super::super::{
    CHECKED, CodecCheckbox, CodecCheckboxProps, CodecShell, ConvertWith, UNCHECKED,
};
use super::controls::{CHOSEN, names, texts};
use super::*;
use crate::entry::ToolView;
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

/// A box that shows in every mode and opens checked, over the first mode,
/// whose conversion writes the state it is handed, as text, before the source.
static ALWAYS: CodecCheckbox = CodecCheckbox {
    label: "Always",
    id: "always-box",
    initial: true,
    only_in: None,
};

fn always_tool() -> CodecCheckboxProps {
    CodecCheckboxProps {
        checkbox: &ALWAYS,
        ..box_tool()
    }
}

fn always_app() -> Element {
    let register_reset = use_callback(|_: Option<EventHandler<()>>| {});
    use_context_provider(|| ToolPresentation::Page { register_reset });
    rsx! {
        CodecShell::<ConvertWith> {
            tool: always_tool().tool(),
            open: open_test as Open,
            controls: Controls(&ALWAYS),
        }
    }
}

fn checked_attributes(edits: &[Mutation]) -> Vec<bool> {
    edits
        .iter()
        .filter_map(|edit| match edit {
            Mutation::SetAttribute {
                name: "checked",
                value: AttributeValue::Bool(on),
                ..
            } => Some(*on),
            _ => None,
        })
        .collect()
}

/// `main`'s `useState(true)`: the box is drawn checked and the source first
/// runs under the state it is handed as text.
#[test]
fn a_box_that_opens_checked_is_drawn_checked_and_runs_the_source_under_it() {
    saved(&[(SOURCE_KEYS[0], r#""Hi""#)]);
    let edits = VirtualDom::new(always_app).rebuild_to_vec().edits;
    assert_eq!(checked_attributes(&edits), [true]);
    assert!(
        texts(&edits).contains(&format!("{CHECKED}:Hi")),
        "{:?}",
        texts(&edits)
    );
}

/// The text a render writes: new nodes, and the nodes whose text changed.
fn written(edits: &[Mutation]) -> Vec<String> {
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

/// What the box does when the visitor clicks it: its change reaches the
/// conversion as `UNCHECKED` and `CHECKED`, the text and nothing else, and
/// runs the source at once.
#[test]
fn a_click_on_the_box_runs_the_source_under_its_state_and_back() {
    saved(&[(SOURCE_KEYS[0], r#""Hi""#)]);
    let mut dom = VirtualDom::new(always_app);
    let boxes = listeners(&mut dom, "change");
    assert_eq!(boxes.len(), 1, "one box listens for a change");
    for (sent, state) in [("false", UNCHECKED), ("true", CHECKED)] {
        send(&dom, boxes[0], sent);
        let edits = dom.render_immediate_to_vec().edits;
        assert!(
            written(&edits).contains(&format!("{state}:Hi")),
            "{:?}",
            written(&edits)
        );
        assert_eq!(checked_attributes(&edits), [sent == "true"]);
    }
}

/// The state is the Tool's, not the mode's: it comes back as it was left.
#[test]
fn the_state_is_kept_over_a_switch_and_a_reset() {
    saved(&[]);
    let (vdom, mut codec) = mount_always();
    vdom.in_runtime(|| {
        assert_eq!(codec.control(), CHECKED);
        codec.choose(UNCHECKED.to_owned());
        codec.switch(1);
        codec.switch(0);
        codec.reset();
        assert_eq!(codec.control(), UNCHECKED);
        codec.input("Hi".to_owned());
        assert_eq!(codec.output(), Ok(Rc::from("false:Hi")));
    });
}

fn mount_always() -> (VirtualDom, Codec<ConvertWith>) {
    let kept = KeptAlways::default();
    let mut vdom = VirtualDom::new(|| {
        let initial = Controls(&ALWAYS).initial();
        let codec = use_codec(always_tool().tool(), open_test as Open, initial);
        use_context::<KeptAlways>().0.set(Some(codec));
        rsx! {}
    })
    .with_root_context(kept.clone());
    vdom.rebuild_in_place();
    let codec = kept.0.get().unwrap();
    (vdom, codec)
}

#[derive(Clone, Default)]
struct KeptAlways(Rc<Cell<Option<Codec<ConvertWith>>>>);

/// `codec_checkbox` hands the shell its box: a Tool opens with it drawn.
#[test]
fn the_constructor_draws_the_box_it_is_given() {
    saved(&[]);
    let mut dom = VirtualDom::new(|| {
        let register_reset = use_callback(|_: Option<EventHandler<()>>| {});
        use_context_provider(|| ToolPresentation::Page { register_reset });
        ToolView::codec_checkbox(always_tool()).into_element()
    });
    let edits = dom.rebuild_to_vec().edits;
    assert!(names(&edits, "id").contains(&"always-box".to_owned()));
    assert!(texts(&edits).contains(&"Always".to_owned()));
    assert_eq!(checked_attributes(&edits), [true]);
}
