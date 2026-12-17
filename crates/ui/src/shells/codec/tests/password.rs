//! What the shell draws for a password, and a source saved for a conversion
//! that waits.

use super::super::controls::Controls;
use super::super::mode::{AsyncMode, ConvertAsync};
use super::super::run::Behaviour;
use super::super::{CodecPassword, CodecPasswordProps, CodecShell};
use super::controls::{names, texts};
use super::later::{GATED, drive, later, mount_later};
use super::*;
use crate::entry::ToolView;
use crate::frame::presentation::ToolPresentation;

static PASSWORD: CodecPassword = CodecPassword {
    label: "Passphrase",
    name: "dialog-passphrase",
    placeholder: "Enter it...",
    only_in: Some("up"),
};

fn tool() -> CodecPasswordProps {
    CodecPasswordProps {
        description: None,
        mode_key: StorageKey::URL_ENCODER_MODE,
        modes: GATED,
        password: &PASSWORD,
    }
}

fn shell(saved_mode: &str) -> Vec<dioxus::core::Mutation> {
    saved(&[(MODE_KEY, saved_mode)]);
    VirtualDom::new(|| {
        let register_reset = use_callback(|_: Option<EventHandler<()>>| {});
        use_context_provider(|| ToolPresentation::Page { register_reset });
        rsx! {
            CodecShell::<ConvertAsync> {
                tool: tool().tool(),
                open: open_test as Open,
                controls: Controls(&PASSWORD),
            }
        }
    })
    .rebuild_to_vec()
    .edits
}

#[test]
fn the_password_is_a_masked_field_named_for_the_specs_with_a_button_to_show_it() {
    let edits = shell(r#""up""#);
    assert!(names(&edits, "type").contains(&"password".to_owned()));
    assert!(!names(&edits, "type").contains(&"text".to_owned()));
    assert!(names(&edits, "name").contains(&"dialog-passphrase".to_owned()));
    assert!(names(&edits, "placeholder").contains(&"Enter it...".to_owned()));
    assert!(names(&edits, "aria-label").contains(&"Show password".to_owned()));
    let texts = texts(&edits);
    assert!(texts.contains(&"Passphrase".to_owned()), "{texts:?}");
    assert!(texts.contains(&"Show".to_owned()), "{texts:?}");
}

#[test]
fn the_password_is_not_drawn_in_a_mode_it_is_not_for() {
    let edits = shell(r#""down""#);
    assert!(!names(&edits, "name").contains(&"dialog-passphrase".to_owned()));
}

#[test]
fn a_source_saved_for_a_waiting_mode_runs_when_the_tool_opens() {
    const SAVING: &[AsyncMode] = &[later("up", Some(KEYS[0]), super::later::at_once)];
    saved(&[(SOURCE_KEYS[0], r#""Hi""#)]);
    let (mut vdom, codec) = mount_later(SAVING, Behaviour::default());
    assert_eq!(vdom.in_runtime(|| codec.output()), Ok(Rc::from("")));
    drive(&mut vdom);
    assert_eq!(vdom.in_runtime(|| codec.output()), Ok(Rc::from(":Hi")));
}

/// `codec_password` hands the shell its password: a Tool opens with it drawn.
#[test]
fn the_constructor_draws_the_password_it_is_given() {
    saved(&[]);
    let mut dom = VirtualDom::new(|| {
        let register_reset = use_callback(|_: Option<EventHandler<()>>| {});
        use_context_provider(|| ToolPresentation::Page { register_reset });
        ToolView::codec_password(tool()).into_element()
    });
    let edits = dom.rebuild_to_vec().edits;
    assert!(names(&edits, "name").contains(&"dialog-passphrase".to_owned()));
}

/// What a password is: no value to start with, a run once the user pauses, and
/// a value that goes when the Tool resets.
#[test]
fn a_password_starts_empty_runs_after_a_pause_and_is_cleared_on_reset() {
    let row = Controls(&PASSWORD);
    assert_eq!(row.initial(), "");
    assert_eq!(row.behaviour(), super::later::PASSWORD);
    assert!(row.shows_in("up") && !row.shows_in("down"));
}
