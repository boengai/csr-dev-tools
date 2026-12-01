//! The controls row: the value of a select reaches the conversion, and what
//! the shell draws for it.

use dioxus::core::{AttributeValue, Mutation};

use super::super::controls::{Controls, select_controls};
use super::super::{
    ChosenMode, CodecSelect, CodecSelectProps, CodecShell, ConvertWith, SelectChoice,
};
use super::*;
use crate::frame::presentation::ToolPresentation;

#[expect(
    clippy::unnecessary_wraps,
    reason = "a mode's conversion is a function of this type"
)]
fn tag(source: &str, control: &str) -> Result<String, String> {
    Ok(format!("{control}:{source}"))
}

fn strict(source: &str, control: &str) -> Result<String, String> {
    if control == "strict" && source.contains('!') {
        Err("no bangs when strict".to_owned())
    } else {
        Ok(source.to_lowercase())
    }
}

const fn chosen(key: &'static str, source_key: StorageKey, convert: ConvertWith) -> ChosenMode {
    ChosenMode {
        key,
        label: key,
        source_label: "Source",
        source_placeholder: "a source",
        result_label: "Result",
        result_placeholder: "a result",
        source_key: Some(source_key),
        convert,
    }
}

const CHOSEN: &[ChosenMode] = &[chosen("up", KEYS[0], tag), chosen("down", KEYS[1], strict)];

static SELECT: CodecSelect = CodecSelect {
    name: "Case",
    options: &[
        SelectChoice {
            value: "loose",
            label: "Loose",
        },
        SelectChoice {
            value: "strict",
            label: "Strict",
        },
    ],
    initial: "loose",
    only_in: Some("down"),
};

fn tool() -> CodecSelectProps {
    CodecSelectProps {
        description: None,
        mode_key: StorageKey::URL_ENCODER_MODE,
        modes: CHOSEN,
        select: &SELECT,
    }
}

/// Where the test component leaves its `Codec`.
#[derive(Clone, Default)]
struct KeptChosen(Rc<Cell<Option<Codec<ConvertWith>>>>);

fn mount_chosen() -> (VirtualDom, Codec<ConvertWith>) {
    let kept = KeptChosen::default();
    let mut vdom = VirtualDom::new(|| {
        let codec = use_codec(tool().tool(), open_test as Open, SELECT.initial);
        use_context::<KeptChosen>().0.set(Some(codec));
        rsx! {}
    })
    .with_root_context(kept.clone());
    vdom.rebuild_in_place();
    let codec = kept.0.get().unwrap();
    (vdom, codec)
}

#[test]
fn a_tool_starts_on_the_initial_choice_and_runs_a_saved_source_under_it() {
    saved(&[(SOURCE_KEYS[0], r#""Hello""#)]);
    let (vdom, codec) = mount_chosen();
    vdom.in_runtime(|| {
        assert_eq!(codec.control(), "loose");
        assert_eq!(codec.output(), Ok(Rc::from("loose:Hello")));
    });
}

#[test]
fn a_choice_runs_the_source_again_at_once_under_the_new_value() {
    saved(&[]);
    let (vdom, mut codec) = mount_chosen();
    vdom.in_runtime(|| {
        codec.input("Hi".to_owned());
        assert_eq!(codec.output(), Ok(Rc::from("loose:Hi")));
        codec.choose("strict".to_owned());
        assert_eq!(codec.control(), "strict");
        assert_eq!(codec.output(), Ok(Rc::from("strict:Hi")));
    });
}

#[test]
fn a_choice_can_turn_an_error_on_and_off() {
    saved(&[]);
    let (vdom, mut codec) = mount_chosen();
    vdom.in_runtime(|| {
        codec.switch(1);
        codec.input("Hey!".to_owned());
        assert_eq!(codec.output(), Ok(Rc::from("hey!")));
        codec.choose("strict".to_owned());
        assert_eq!(codec.output(), Err("no bangs when strict".to_owned()));
        codec.choose("loose".to_owned());
        assert_eq!(codec.output(), Ok(Rc::from("hey!")));
    });
}

#[test]
fn a_choice_with_a_blank_source_changes_only_the_choice() {
    let store = saved(&[]);
    let (vdom, mut codec) = mount_chosen();
    vdom.in_runtime(|| {
        codec.choose("strict".to_owned());
        assert_eq!(codec.control(), "strict");
        assert_eq!(codec.output(), Ok(Rc::from("")));
    });
    assert!(store.snapshot().is_empty(), "a choice is not saved");
}

#[test]
fn the_choice_is_kept_over_a_switch_and_a_reset() {
    saved(&[(SOURCE_KEYS[1], r#""Down!""#)]);
    let (vdom, mut codec) = mount_chosen();
    vdom.in_runtime(|| {
        codec.choose("strict".to_owned());
        codec.switch(1);
        assert_eq!(codec.output(), Err("no bangs when strict".to_owned()));
        codec.reset();
        assert_eq!(codec.control(), "strict");
        assert_eq!(codec.output(), Ok(Rc::from("")));
    });
}

#[test]
fn the_select_shows_in_the_mode_it_is_for_and_in_every_mode_without_one() {
    let row = |only_in| Controls {
        select: Box::leak(Box::new(CodecSelect { only_in, ..SELECT })),
        draw: select_controls,
    };
    assert!(row(Some("down")).shows_in("down"));
    assert!(!row(Some("down")).shows_in("up"));
    assert!(row(None).shows_in("up") && row(None).shows_in("down"));
    assert_eq!(row(None).initial(), "loose");
}

fn names(edits: &[Mutation], name: &str) -> Vec<String> {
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

fn texts(edits: &[Mutation]) -> Vec<String> {
    edits
        .iter()
        .filter_map(|edit| match edit {
            Mutation::CreateTextNode { value, .. } => Some(value.clone()),
            _ => None,
        })
        .collect()
}

fn app() -> Element {
    let register_reset = use_callback(|_: Option<EventHandler<()>>| {});
    use_context_provider(|| ToolPresentation::Page { register_reset });
    let controls = Controls {
        select: &SELECT,
        draw: select_controls,
    };
    rsx! {
        CodecShell::<ConvertWith> { tool: tool().tool(), open: open_test as Open, controls }
    }
}

/// The shell, open in the mode saved.
fn shell(saved_mode: &str) -> Vec<Mutation> {
    saved(&[(MODE_KEY, saved_mode)]);
    VirtualDom::new(app).rebuild_to_vec().edits
}

#[test]
fn the_row_draws_a_select_named_for_what_it_chooses_showing_the_choice() {
    let edits = shell(r#""down""#);
    assert!(names(&edits, "aria-label").contains(&"Case".to_owned()));
    assert!(
        texts(&edits).contains(&"Loose".to_owned()),
        "{:?}",
        texts(&edits)
    );
}

#[test]
fn the_row_is_not_drawn_in_a_mode_it_is_not_for() {
    let edits = shell(r#""up""#);
    assert!(!names(&edits, "aria-label").contains(&"Case".to_owned()));
}

#[test]
fn a_choice_keeps_the_status_of_a_source_that_cannot_be_edited() {
    saved(&[(SOURCE_KEYS[0], r#""Hi""#)]);
    let (vdom, mut codec) = mount_chosen();
    vdom.in_runtime(|| {
        codec.fail("no editor".to_owned());
        codec.choose("strict".to_owned());
        assert_eq!(codec.control(), "strict");
        assert_eq!(codec.output(), Err("no editor".to_owned()));
    });
}

#[test]
fn a_choice_runs_again_once_the_editor_works_again() {
    saved(&[(SOURCE_KEYS[1], r#""Down!""#)]);
    let (vdom, mut codec) = mount_chosen();
    vdom.in_runtime(|| {
        // A mode has an editor of its own: a switch mounts a new one.
        codec.fail("no editor".to_owned());
        codec.switch(1);
        codec.choose("strict".to_owned());
        assert_eq!(codec.output(), Err("no bangs when strict".to_owned()));
        // So does a source typed in one that works.
        codec.fail("no editor".to_owned());
        codec.input("Hi".to_owned());
        codec.choose("loose".to_owned());
        assert_eq!(codec.output(), Ok(Rc::from("hi")));
    });
}
