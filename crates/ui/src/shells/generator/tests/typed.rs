//! The typed setter: what is typed is in the options at once, and is saved and
//! run after the pause. The host has no timers, so a change settles at once
//! there; the part that waits is held by hand (`Typing::hold`).

use super::super::props::{LiveTypedTextProps, TextOutput};
use super::super::typed::{TypedTextShell, Typing, use_typing};
use super::*;
use crate::components::code_field::tests::settle;
use crate::frame::presentation::ToolPresentation;
use crate::test_support::click::{click, click_listeners, with_clicks};

type Text = Typing<Bag, String>;

fn line(bag: &Bag) -> Result<String, String> {
    RUNS.with(|runs| runs.set(runs.get() + 1));
    if bag.times > 100 {
        return Err("Too many".to_owned());
    }
    Ok(format!("{bag:?}"))
}

/// Where the test component leaves its `Typing`.
#[derive(Clone, Default)]
struct Kept(Rc<Cell<Option<Text>>>);

fn mount_typing() -> (VirtualDom, Text) {
    let kept = Kept::default();
    let mut vdom = VirtualDom::new(|| {
        let typing = use_typing(line, StorageKey::PASSWORD_GENERATOR, open_test as Open);
        use_context::<Kept>().0.set(Some(typing));
        rsx! {}
    })
    .with_root_context(kept.clone());
    vdom.rebuild_in_place();
    let typing = kept.0.get().unwrap();
    (vdom, typing)
}

fn shout() -> Edit<Bag> {
    Box::new(|bag: &mut Bag| bag.shout = true)
}

fn times(times: u32) -> Edit<Bag> {
    Box::new(move |bag: &mut Bag| bag.times = times)
}

/// With no timers a typed change is saved and run at once.
#[test]
fn a_typed_change_on_the_host_is_saved_and_run_at_once() {
    let store = saved("{}");
    let (vdom, mut typing) = mount_typing();
    vdom.in_runtime(|| {
        typing.type_in(times(5));
        assert_eq!(typing.generator.peek_options().times, 5);
        assert!(typing.generator.output().is_some_and(|run| run.is_ok()));
    });
    assert_eq!(store.snapshot()[KEY], r#"{"shout":false,"times":5}"#);
    assert_eq!(RUNS.with(Cell::get), 1);
}

/// A typed change that leaves the options as they were is nothing to wait for.
#[test]
fn a_typed_change_that_changes_nothing_saves_and_runs_nothing() {
    let store = saved("{}");
    let (vdom, mut typing) = mount_typing();
    vdom.in_runtime(|| typing.type_in(times(2)));
    assert_eq!(store.snapshot()[KEY], "{}");
    assert_eq!(RUNS.with(Cell::get), 0);
}

/// A change made before the pause is over takes what was typed with it:
/// `main`'s `inputsRef` composes the two.
#[test]
fn an_instant_change_before_the_pause_saves_and_runs_with_what_was_typed() {
    let store = saved("{}");
    let (vdom, mut typing) = mount_typing();
    vdom.in_runtime(|| {
        assert!(typing.hold(times(7)));
        typing.set(shout());
        assert_eq!(
            typing.generator.peek_options(),
            Bag {
                shout: true,
                times: 7
            }
        );
    });
    assert_eq!(store.snapshot()[KEY], r#"{"shout":true,"times":7}"#);
    assert_eq!(RUNS.with(Cell::get), 1, "one run for the two changes");
}

/// An instant change that changes nothing still ends the pause: what was typed
/// is saved and run, not left to a timer that was cancelled.
#[test]
fn an_instant_change_that_changes_nothing_still_settles_what_was_typed() {
    let store = saved("{}");
    let (vdom, mut typing) = mount_typing();
    vdom.in_runtime(|| {
        assert!(typing.hold(times(9)));
        typing.set(times(9));
    });
    assert_eq!(store.snapshot()[KEY], r#"{"shout":false,"times":9}"#);
    assert_eq!(RUNS.with(Cell::get), 1);
}

/// With nothing typed, an instant change that changes nothing runs nothing, as
/// a slider's number box losing focus must not.
#[test]
fn an_instant_change_that_changes_nothing_with_nothing_typed_runs_nothing() {
    saved("{}");
    let (vdom, mut typing) = mount_typing();
    vdom.in_runtime(|| typing.set(times(2)));
    assert_eq!(RUNS.with(Cell::get), 0);
}

/// Closing the dialog before the pause is over saves what was typed.
#[test]
fn closing_saves_what_was_typed_and_drops_the_output() {
    let store = saved("{}");
    let (vdom, mut typing) = mount_typing();
    vdom.in_runtime(|| {
        typing.generator.generate();
        assert!(typing.hold(times(4)));
        typing.close();
        assert_eq!(typing.generator.output(), None);
    });
    assert_eq!(store.snapshot()[KEY], r#"{"shout":false,"times":4}"#);
}

/// Leaving the page (the Tool unmounting) saves what was typed.
#[test]
fn dropping_the_tool_saves_what_was_typed() {
    let store = saved("{}");
    let (vdom, mut typing) = mount_typing();
    vdom.in_runtime(|| assert!(typing.hold(times(6))));
    assert_eq!(store.snapshot()[KEY], "{}", "saved before the pause");
    drop(vdom);
    assert_eq!(store.snapshot()[KEY], r#"{"shout":false,"times":6}"#);
}

/// Two buttons, one for each setter the shell hands the Tool.
fn draw_both(_: &Bag, set: Callback<Edit<Bag>>, type_in: Callback<Edit<Bag>>) -> Element {
    rsx! {
        button { onclick: move |_| set.call(shout()), "Shout" }
        button { onclick: move |_| type_in.call(times(3)), "Three" }
    }
}

fn app() -> Element {
    let register_reset = use_callback(|_: Option<EventHandler<()>>| {});
    use_context_provider(|| ToolPresentation::Page { register_reset });
    let tool: LiveTypedTextProps<Bag> = LiveTypedTextProps {
        title: "Say".to_owned(),
        description: None,
        trigger_label: "Say",
        storage_key: StorageKey::PASSWORD_GENERATOR,
        options: draw_both,
        generate: line,
        output: TextOutput {
            label: "Line",
            placeholder: "Pick a count",
        },
    };
    rsx! {
        TypedTextShell::<Bag> { tool, open: open_test as Open }
    }
}

/// The shell hands the Tool both setters, and each one saves what it sets: a
/// typed change settles at once on the host, which has no timers.
#[test]
fn the_shell_gives_the_tool_both_setters() {
    let store = saved("{}");
    let mut dom = VirtualDom::new(app);
    let listeners = click_listeners(&mut dom);
    settle(&mut dom);
    assert_eq!(RUNS.with(Cell::get), 1, "opening runs the Tool once");
    assert_eq!(listeners.len(), 3, "the two buttons, and the Copy");
    // The Copy is drawn first, as the live shell's.
    let (instant, typed) = (listeners[1], listeners[2]);
    with_clicks(|| click(&mut dom, instant));
    assert_eq!(store.snapshot()[KEY], r#"{"shout":true,"times":2}"#);
    with_clicks(|| click(&mut dom, typed));
    assert_eq!(store.snapshot()[KEY], r#"{"shout":true,"times":3}"#);
    assert_eq!(RUNS.with(Cell::get), 3);
}

/// The page is left (`pagehide` saves what was typed) and comes back, and an
/// instant change that changes nothing follows before the pause is over: the
/// run that was waiting still happens, so the output is not left stale.
#[test]
fn a_run_waiting_for_the_pause_is_not_lost_when_the_page_saved_what_was_typed() {
    let store = saved("{}");
    let (vdom, mut typing) = mount_typing();
    vdom.in_runtime(|| {
        assert!(typing.hold(times(8)));
        typing.expect_run();
        typing.leave_page();
        assert_eq!(RUNS.with(Cell::get), 0);
        typing.set(times(8));
        assert_eq!(RUNS.with(Cell::get), 1, "the waiting run was dropped");
    });
    assert_eq!(store.snapshot()[KEY], r#"{"shout":false,"times":8}"#);
}
