//! The run that waits: a slow Tool's output arrives later, a newer run or the
//! dialog closing makes an earlier one stale, and the output of the run before
//! is hidden while one is awaited.

use std::cell::RefCell;
use std::future::poll_fn;
use std::task::{Poll, Waker};
use std::time::Duration;

use dioxus::core::Mutation;

use super::super::FilesShell;
use super::super::action::seconds;
use super::super::files::{FilesProps, GeneratorFile};
use super::super::props::{GeneratorProps, Making};
use super::super::waits::Waits;
use super::files::{OUTPUT, file};
use super::*;
use crate::components::code_field::tests::settle;
use crate::frame::presentation::ToolPresentation;
use crate::test_support::click::{click, click_listeners, with_clicks};

/// What a run of the test Tool is waiting for, and who to tell when it comes.
#[derive(Default)]
struct Gate {
    answer: RefCell<Option<Result<Vec<GeneratorFile>, String>>>,
    waker: RefCell<Option<Waker>>,
}

thread_local! {
    /// The runs the Tool has started, in order.
    static GATES: RefCell<Vec<Rc<Gate>>> = const { RefCell::new(Vec::new()) };
}

/// A run that is ready when `answer` says so.
fn keys(_: Bag) -> Making<Vec<GeneratorFile>> {
    let gate = Rc::new(Gate::default());
    GATES.with(|gates| gates.borrow_mut().push(Rc::clone(&gate)));
    Box::pin(poll_fn(move |cx| {
        if let Some(made) = gate.answer.take() {
            return Poll::Ready(made);
        }
        *gate.waker.borrow_mut() = Some(cx.waker().clone());
        Poll::Pending
    }))
}

/// Tells the `run`th run what it came to.
fn answer(run: usize, made: Result<Vec<GeneratorFile>, String>) {
    let gate = GATES.with(|gates| Rc::clone(&gates.borrow()[run]));
    *gate.answer.borrow_mut() = Some(made);
    if let Some(waker) = gate.waker.take() {
        waker.wake();
    }
}

type Keys = Generator<Bag, Vec<GeneratorFile>, Waits<Bag, Vec<GeneratorFile>>>;

#[derive(Clone, Default)]
struct KeptKeys(Rc<Cell<Option<Keys>>>);

fn mount_keys() -> (VirtualDom, Keys) {
    GATES.with(|gates| gates.borrow_mut().clear());
    let kept = KeptKeys::default();
    let mut vdom = VirtualDom::new(|| {
        let generator = use_generator(
            Waits::new(keys),
            StorageKey::PASSWORD_GENERATOR,
            open_test as Open,
        );
        use_context::<KeptKeys>().0.set(Some(generator));
        rsx! {}
    })
    .with_root_context(kept.clone());
    vdom.rebuild_in_place();
    let generator = kept.0.get().unwrap();
    (vdom, generator)
}

fn made(items: &[GeneratorFile]) -> Rc<Vec<GeneratorFile>> {
    Rc::new(items.to_vec())
}

/// A run is awaited from the call, shows nothing until it arrives, and then
/// shows what it came to.
#[test]
fn a_run_is_busy_and_shows_nothing_until_it_arrives() {
    let (mut vdom, mut generator) = mount_keys();
    vdom.in_scope(ScopeId::APP, || {
        assert!(!generator.busy(), "idle before a run");
        generator.generate();
        assert!(generator.busy());
        assert_eq!(generator.output(), None);
    });
    answer(0, Ok(vec![file("a.pem", "A")]));
    settle(&mut vdom);
    vdom.in_scope(ScopeId::APP, || {
        assert!(!generator.busy());
        assert_eq!(generator.output(), Some(Ok(made(&[file("a.pem", "A")]))));
    });
}

/// Another run hides the output of the one before it at once, and the output
/// stays hidden until the new one arrives.
#[test]
fn a_new_run_hides_the_output_of_the_run_before() {
    let (mut vdom, mut generator) = mount_keys();
    vdom.in_scope(ScopeId::APP, || generator.generate());
    answer(0, Ok(vec![file("a.pem", "A")]));
    settle(&mut vdom);
    vdom.in_scope(ScopeId::APP, || {
        generator.generate();
        assert!(generator.busy());
        assert_eq!(generator.output(), None, "the old keys stayed on show");
    });
}

/// A run that a newer one overtook is dropped when it arrives, whichever
/// arrives first.
#[test]
fn a_run_a_newer_run_overtook_is_dropped() {
    let (mut vdom, mut generator) = mount_keys();
    vdom.in_scope(ScopeId::APP, || {
        generator.generate();
        generator.generate();
    });
    answer(0, Ok(vec![file("old.pem", "OLD")]));
    settle(&mut vdom);
    vdom.in_scope(ScopeId::APP, || {
        assert!(generator.busy(), "the newer run is still awaited");
        assert_eq!(generator.output(), None, "the stale run was shown");
    });
    answer(1, Ok(vec![file("new.pem", "NEW")]));
    settle(&mut vdom);
    vdom.in_scope(ScopeId::APP, || {
        assert!(!generator.busy());
        assert_eq!(
            generator.output(),
            Some(Ok(made(&[file("new.pem", "NEW")])))
        );
    });
}

/// Closing the dialog while a run is awaited drops it: what arrives after is
/// never shown, so a key made after the close does not appear on reopening.
#[test]
fn closing_drops_the_run_awaited() {
    let (mut vdom, mut generator) = mount_keys();
    vdom.in_scope(ScopeId::APP, || {
        generator.generate();
        generator.clear();
        assert!(!generator.busy(), "closing left the run awaited");
    });
    answer(0, Ok(vec![file("late.pem", "LATE")]));
    settle(&mut vdom);
    vdom.in_scope(ScopeId::APP, || {
        assert_eq!(generator.output(), None, "a key arrived after the close");
    });
}

/// A run that fails is the reason in the status slot, and is no longer awaited.
#[test]
fn a_run_that_fails_is_its_reason() {
    let (mut vdom, mut generator) = mount_keys();
    vdom.in_scope(ScopeId::APP, || generator.generate());
    answer(
        0,
        Err("Key generation failed. Please try again.".to_owned()),
    );
    settle(&mut vdom);
    vdom.in_scope(ScopeId::APP, || {
        assert!(!generator.busy());
        assert_eq!(
            generator.shown().1.as_deref(),
            Some("Key generation failed. Please try again.")
        );
    });
}

#[test]
fn the_time_on_the_button_is_in_tenths_of_a_second() {
    for (millis, want) in [
        (0, "0.0"),
        (49, "0.0"),
        (51, "0.1"),
        (1_250, "1.2"),
        (12_340, "12.3"),
    ] {
        assert_eq!(seconds(Duration::from_millis(millis)), want, "{millis} ms");
    }
}

fn keys_tool() -> FilesProps<Bag> {
    GeneratorProps {
        title: "Keys".to_owned(),
        description: None,
        trigger_label: "Keys",
        storage_key: StorageKey::PASSWORD_GENERATOR,
        options: draw,
        generate: keys,
        generate_label: "Make keys",
        output: OUTPUT,
    }
}

fn keys_app() -> Element {
    let register_reset = use_callback(|_: Option<EventHandler<()>>| {});
    use_context_provider(|| ToolPresentation::Page { register_reset });
    rsx! {
        FilesShell::<Bag> { tool: keys_tool(), open: open_test as Open }
    }
}

fn shown(edits: Vec<Mutation>) -> Vec<String> {
    edits
        .into_iter()
        .filter_map(|edit| match edit {
            Mutation::CreateTextNode { value, .. } | Mutation::SetText { value, .. } => Some(value),
            _ => None,
        })
        .collect()
}

/// Opening starts a run, and the button says so and is not pressed again by a
/// click, or ⌘↵ which calls the same callback: still one run. The keys are
/// drawn when they arrive, and the button is Generate again.
#[test]
fn while_a_run_is_awaited_the_button_says_so_and_a_press_starts_nothing() {
    GATES.with(|gates| gates.borrow_mut().clear());
    saved("{}");
    let mut dom = VirtualDom::new(keys_app);
    let listeners = click_listeners(&mut dom);
    assert_eq!(
        listeners.len(),
        2,
        "an option and Generate: nothing to copy"
    );
    let opened = shown(settle(&mut dom));
    assert_eq!(
        GATES.with(|gates| gates.borrow().len()),
        1,
        "opening runs once"
    );
    assert!(
        opened.contains(&"Generating… 0.0s".to_owned()),
        "{opened:?}"
    );
    assert!(!opened.contains(&"Make keys".to_owned()), "{opened:?}");
    with_clicks(|| click(&mut dom, listeners[0]));
    assert_eq!(
        GATES.with(|gates| gates.borrow().len()),
        1,
        "a press ran the Tool while one was awaited"
    );
    answer(0, Ok(vec![file("public.pem", "PUB")]));
    let arrived = shown(settle(&mut dom));
    assert!(
        arrived.contains(&"Key public.pem".to_owned()),
        "{arrived:?}"
    );
    assert!(arrived.contains(&"Make keys".to_owned()), "{arrived:?}");
    with_clicks(|| click(&mut dom, listeners[0]));
    assert_eq!(
        GATES.with(|gates| gates.borrow().len()),
        2,
        "Generate ran the Tool once nothing was awaited"
    );
}
