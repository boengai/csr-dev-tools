//! A conversion that waits (`main`'s async `compute`): its output is shown when
//! it arrives, and a result that arrives after a newer run, a switch, a reset
//! or a failure is dropped. And the password, whose value is handed to the
//! conversion as text, kept out of storage and dropped on reset.

use std::cell::RefCell;
use std::future::Future;
use std::pin::{Pin, pin};
use std::task::{Context, Poll, Waker};

use super::super::mode::{AsyncMode, ConvertAsync, Waiting};
use super::super::run::{Behaviour, use_codec_with};
use super::*;

/// What a gated conversion waits for: one run's result, and the waker of the
/// task that waits for it.
#[derive(Default)]
pub(super) struct Gate {
    result: RefCell<Option<Result<String, String>>>,
    waker: RefCell<Option<Waker>>,
}

impl Gate {
    /// The conversion's result is `result` from now on.
    pub(super) fn open(&self, result: Result<String, String>) {
        *self.result.borrow_mut() = Some(result);
        if let Some(waker) = self.waker.borrow_mut().take() {
            waker.wake();
        }
    }
}

struct Waits(Rc<Gate>);

impl Future for Waits {
    type Output = Result<String, String>;

    fn poll(self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<Self::Output> {
        if let Some(result) = self.0.result.borrow_mut().take() {
            return Poll::Ready(result);
        }
        *self.0.waker.borrow_mut() = Some(context.waker().clone());
        Poll::Pending
    }
}

thread_local! {
    /// Each run of `gated`, in the order they were asked for, with what it was
    /// handed.
    static RUNS: RefCell<Vec<(String, String, Rc<Gate>)>> = const { RefCell::new(Vec::new()) };
}

/// A conversion that answers when the test says: its run is in `RUNS`.
fn gated(source: String, control: String) -> Waiting {
    let gate = Rc::new(Gate::default());
    RUNS.with(|runs| runs.borrow_mut().push((source, control, Rc::clone(&gate))));
    Box::pin(Waits(gate))
}

/// A conversion that answers at once, with what it was handed.
pub(super) fn at_once(source: String, control: String) -> Waiting {
    Box::pin(async move { Ok(format!("{control}:{source}")) })
}

pub(super) const fn later(
    key: &'static str,
    source_key: Option<StorageKey>,
    convert: ConvertAsync,
) -> AsyncMode {
    AsyncMode {
        key,
        label: key,
        source_label: "Source",
        source_placeholder: "a source",
        result_label: "Result",
        result_placeholder: "a result",
        source_key,
        convert,
    }
}

pub(super) const GATED: &[AsyncMode] = &[later("up", None, gated), later("down", None, at_once)];

/// A password's behaviour, as `CodecPassword` gives it.
pub(super) const PASSWORD: Behaviour = Behaviour {
    after_pause: true,
    clears_on_reset: true,
};

pub(super) fn mount_later(
    modes: &'static [AsyncMode],
    behaviour: Behaviour,
) -> (VirtualDom, Codec<ConvertAsync>) {
    RUNS.with(|runs| runs.borrow_mut().clear());
    // A test that mounts again must open in the first mode, not the one the
    // last mount switched to.
    saved(&[(MODE_KEY, r#""up""#)]);
    let kept: Rc<Cell<Option<Codec<ConvertAsync>>>> = Rc::default();
    let mut vdom = VirtualDom::new(|| {
        let tool = CodecProps {
            description: None,
            mode_key: StorageKey::URL_ENCODER_MODE,
            modes: use_context::<&'static [AsyncMode]>(),
        };
        let codec = use_codec_with(tool, open_test, "", use_context::<Behaviour>());
        use_context::<Rc<Cell<Option<Codec<ConvertAsync>>>>>().set(Some(codec));
        rsx! {}
    })
    .with_root_context(Rc::clone(&kept))
    .with_root_context(modes)
    .with_root_context(behaviour);
    vdom.rebuild_in_place();
    let codec = kept.get().unwrap();
    (vdom, codec)
}

/// Lets the tasks the shell spawned run as far as they can.
pub(super) fn drive(vdom: &mut VirtualDom) {
    let mut context = Context::from_waker(Waker::noop());
    for _ in 0..4 {
        let mut work = pin!(vdom.wait_for_work());
        work.as_mut().poll(&mut context).is_ready();
    }
}

/// What the `n`th run of `gated` was asked, and the way to answer it.
pub(super) fn run(n: usize) -> (String, String, Rc<Gate>) {
    RUNS.with(|runs| runs.borrow()[n].clone())
}

pub(super) fn runs() -> usize {
    RUNS.with(|runs| runs.borrow().len())
}

#[test]
fn the_output_is_shown_when_it_arrives_and_not_before() {
    let (mut vdom, mut codec) = mount_later(GATED, Behaviour::default());
    vdom.in_runtime(|| codec.input("abc".to_owned()));
    drive(&mut vdom);
    assert_eq!(runs(), 1);
    assert_eq!(run(0).0, "abc");
    assert_eq!(vdom.in_runtime(|| codec.output()), Ok(Rc::from("")));

    run(0).2.open(Ok("ABC".to_owned()));
    drive(&mut vdom);
    assert_eq!(vdom.in_runtime(|| codec.output()), Ok(Rc::from("ABC")));
}

#[test]
fn an_error_arrives_as_the_status() {
    let (mut vdom, mut codec) = mount_later(GATED, Behaviour::default());
    vdom.in_runtime(|| codec.input("abc".to_owned()));
    drive(&mut vdom);
    run(0).2.open(Err("no".to_owned()));
    drive(&mut vdom);
    assert_eq!(vdom.in_runtime(|| codec.output()), Err("no".to_owned()));
}

#[test]
fn a_mode_that_answers_at_once_shows_it_after_one_turn() {
    let (mut vdom, mut codec) = mount_later(GATED, Behaviour::default());
    vdom.in_runtime(|| {
        codec.switch(1);
        codec.input("abc".to_owned());
    });
    drive(&mut vdom);
    assert_eq!(vdom.in_runtime(|| codec.output()), Ok(Rc::from(":abc")));
}

#[test]
fn a_blank_source_is_the_empty_state_with_no_run() {
    let (mut vdom, mut codec) = mount_later(GATED, Behaviour::default());
    vdom.in_runtime(|| codec.input("  \n".to_owned()));
    drive(&mut vdom);
    assert_eq!(runs(), 0);
    assert_eq!(vdom.in_runtime(|| codec.output()), Ok(Rc::from("")));
}

#[test]
fn the_conversion_is_handed_the_password_as_text() {
    let (mut vdom, mut codec) = mount_later(GATED, PASSWORD);
    vdom.in_runtime(|| {
        codec.input("abc".to_owned());
        codec.choose("hunter2".to_owned());
    });
    drive(&mut vdom);
    let (source, control, _) = run(runs() - 1);
    assert_eq!((source.as_str(), control.as_str()), ("abc", "hunter2"));
}

#[test]
fn the_password_is_dropped_when_the_tool_resets_and_kept_over_a_switch() {
    let (vdom, mut codec) = mount_later(GATED, PASSWORD);
    vdom.in_runtime(|| {
        codec.choose("hunter2".to_owned());
        codec.switch(1);
        assert_eq!(codec.control(), "hunter2");
        codec.reset();
        assert_eq!(codec.control(), "");
    });
}

#[test]
fn a_control_that_is_not_a_password_is_kept_over_a_reset() {
    let (vdom, mut codec) = mount_later(GATED, Behaviour::default());
    vdom.in_runtime(|| {
        codec.choose("strict".to_owned());
        codec.reset();
        assert_eq!(codec.control(), "strict");
    });
}

#[test]
fn the_password_is_never_written_to_the_store() {
    let store = saved(&[]);
    let (mut vdom, mut codec) = mount_later(GATED, PASSWORD);
    vdom.in_runtime(|| {
        codec.input("secret source".to_owned());
        codec.choose("hunter2".to_owned());
        codec.switch(1);
        codec.input("more".to_owned());
        codec.reset();
    });
    drive(&mut vdom);
    let written = format!("{:?}", store.snapshot());
    assert!(!written.contains("hunter2"), "{written}");
    assert!(!written.contains("secret source"), "{written}");
}
