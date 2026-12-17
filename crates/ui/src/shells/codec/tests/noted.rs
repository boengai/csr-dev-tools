//! A conversion that warns (`main`'s `notices`): what it says of the source goes
//! with the output it gave, and is gone when that is.

use dioxus::core::Mutation;

use super::super::CodecShell;
use super::super::mode::{ConvertNoted, Noted, NotedMode};
use super::super::run::Behaviour;
use super::super::run::use_codec_with;
use super::*;
use crate::frame::presentation::ToolPresentation;

/// The output, and a notice for each `!` in the source. A `?` refuses it.
fn warns(source: &str) -> Result<Noted, String> {
    if source.contains('?') {
        return Err("no questions".to_owned());
    }
    Ok(Noted {
        text: source.to_uppercase(),
        notices: source.matches('!').map(|_| "loud".to_owned()).collect(),
    })
}

const fn noted(key: &'static str, source_key: Option<StorageKey>) -> NotedMode {
    NotedMode {
        key,
        label: key,
        source_label: "Source",
        source_placeholder: "a source",
        result_label: "Result",
        result_placeholder: "a result",
        source_key,
        convert: warns,
    }
}

/// No notices.
const NONE: [&str; 0] = [];

const NOTING: &[NotedMode] = &[noted("up", Some(KEYS[0])), noted("down", Some(KEYS[1]))];

fn mount_noted() -> (VirtualDom, Codec<ConvertNoted>) {
    let kept: Rc<Cell<Option<Codec<ConvertNoted>>>> = Rc::default();
    let mut vdom = VirtualDom::new(|| {
        let tool = CodecProps {
            description: None,
            mode_key: StorageKey::URL_ENCODER_MODE,
            modes: NOTING,
        };
        let codec = use_codec_with(tool, open_test, "", Behaviour::default());
        use_context::<Rc<Cell<Option<Codec<ConvertNoted>>>>>().set(Some(codec));
        rsx! {}
    })
    .with_root_context(Rc::clone(&kept));
    vdom.rebuild_in_place();
    let codec = kept.get().unwrap();
    (vdom, codec)
}

#[test]
fn the_notices_come_with_the_output() {
    saved(&[]);
    let (vdom, mut codec) = mount_noted();
    vdom.in_runtime(|| {
        assert_eq!(codec.notices(), NONE);
        codec.input("hi!!".to_owned());
        assert_eq!(codec.output(), Ok(Rc::from("HI!!")));
        assert_eq!(codec.notices(), ["loud", "loud"]);
        codec.input("hi".to_owned());
        assert_eq!(codec.notices(), NONE, "a source with none has none");
    });
}

#[test]
fn a_source_saved_opens_with_its_notices() {
    saved(&[(SOURCE_KEYS[0], r#""saved!""#)]);
    let (vdom, codec) = mount_noted();
    vdom.in_runtime(|| {
        assert_eq!(codec.output(), Ok(Rc::from("SAVED!")));
        assert_eq!(codec.notices(), ["loud"]);
    });
}

#[test]
fn a_refused_source_has_no_notices_of_the_last_one() {
    saved(&[]);
    let (vdom, mut codec) = mount_noted();
    vdom.in_runtime(|| {
        codec.input("hi!".to_owned());
        codec.input("hi!?".to_owned());
        assert_eq!(codec.output(), Err("no questions".to_owned()));
        assert_eq!(codec.notices(), NONE);
    });
}

#[test]
fn a_blank_source_a_switch_and_a_reset_clear_them() {
    saved(&[(SOURCE_KEYS[1], r#""other!""#)]);
    let (vdom, mut codec) = mount_noted();
    vdom.in_runtime(|| {
        codec.input("hi!".to_owned());
        codec.input("  ".to_owned());
        assert_eq!(codec.notices(), NONE, "blank");
        codec.input("hi!".to_owned());
        codec.switch(1);
        assert_eq!(codec.output(), Ok(Rc::from("OTHER!")));
        assert_eq!(codec.notices(), ["loud"], "the other mode's own");
        codec.switch(0);
        assert_eq!(codec.notices(), ["loud"], "the saved source ran again");
        codec.reset();
        assert!(codec.output().unwrap().is_empty());
        assert_eq!(codec.notices(), NONE, "reset");
    });
}

/// A Tool that does not warn never shows a notice.
#[test]
fn a_conversion_that_cannot_warn_has_no_notices() {
    saved(&[]);
    let (vdom, mut codec) = mount(SAVING);
    vdom.in_runtime(|| {
        codec.input("hi".to_owned());
        assert_eq!(codec.notices(), NONE);
    });
}

/// The Tool on its own page, where the status slot is in the page.
#[expect(non_snake_case, reason = "a component, named as one")]
fn Page() -> Element {
    use_context_provider(|| ToolPresentation::Page {
        register_reset: Callback::new(|_| {}),
    });
    let tool = CodecProps {
        description: None,
        mode_key: StorageKey::URL_ENCODER_MODE,
        modes: NOTING,
    };
    rsx! {
        CodecShell::<ConvertNoted> { tool, open: open_test as Open, controls: None }
    }
}

/// The shell gives the notices to the status slot, which says them as a status.
#[test]
fn the_shell_draws_the_notices_in_the_status_slot() {
    saved(&[(SOURCE_KEYS[0], r#""saved!!""#)]);
    let mut vdom = VirtualDom::new(Page);
    let texts: Vec<String> = vdom
        .rebuild_to_vec()
        .edits
        .into_iter()
        .filter_map(|edit| match edit {
            Mutation::CreateTextNode { value, .. } => Some(value),
            _ => None,
        })
        .collect();
    assert_eq!(
        texts.iter().filter(|text| *text == "loud").count(),
        2,
        "{texts:?}"
    );
}

/// A source without a warning draws none.
#[test]
fn the_shell_draws_no_notice_for_a_source_that_has_none() {
    saved(&[(SOURCE_KEYS[0], r#""saved""#)]);
    let mut vdom = VirtualDom::new(Page);
    let drawn = vdom
        .rebuild_to_vec()
        .edits
        .into_iter()
        .any(|edit| matches!(edit, Mutation::CreateTextNode { value, .. } if value == "loud"));
    assert!(!drawn);
}
