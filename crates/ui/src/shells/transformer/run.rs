//! The Tool computation pipeline as the shell uses it: the source, and the
//! output it runs to 300 ms after the last keystroke (`docs/ux/README.md` →
//! "Run timing"). A Tool that saves its source has it restored on mount and
//! written 300 ms after the last keystroke, and one whose controls are saved
//! with it has them restored and written too.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use dioxus::prelude::*;
use platform::events::on_page_hide;
use platform::timers::Timeout;

use super::kind::Compute;
use crate::components::field_list::Field;
use crate::text::trim_js;

const DEBOUNCE: Duration = Duration::from_millis(300);

/// A Tool's saved source, and the choice saved with it, as the pipeline sees
/// them. The shell reaches them only through a function pointer to their opener,
/// so a Tool that saves nothing keeps `persist` and `serde_json` out of its
/// module (each Tool's module has a byte ceiling).
pub(super) trait SavedSource {
    /// Takes `source` and `choice` to be written by the next
    /// [`flush`](Self::flush). A Tool whose controls are not saved has `""`.
    fn hold(&self, source: String, choice: String);
    /// Writes what was held.
    fn flush(&self);
}

/// A saved source, the text it holds, and the choice saved with it: `None` for
/// a Tool whose controls are not saved, and for one whose controls were never
/// saved no more than their defaults.
pub(super) type Opened = (Rc<dyn SavedSource>, String, Option<String>);

/// Opens the source saved under a key.
pub(super) type Open = fn(&'static str) -> Opened;

/// What the source ran to. The rows are shared, so reading them, as the shell
/// does on every keystroke, copies none of them.
pub(super) type Output = Result<Rc<[Field]>, String>;

/// What a keystroke waits for, in one signal: `Transform` is at Clippy's size
/// limit for a value passed by value.
#[derive(Default)]
struct Waiting {
    /// The pending run. Replacing or clearing it cancels it.
    timer: Option<Timeout>,
    /// The source has changed since the output was made from it.
    stale: bool,
}

/// The source the user typed and what it ran to. `Ok` and no rows is the
/// empty state.
#[derive(Clone, Copy, PartialEq)]
pub(super) struct Transform {
    source: Signal<String>,
    output: Signal<Output>,
    /// The run a keystroke waits for.
    waiting: Signal<Waiting>,
    /// The option chosen, `""` for a Tool with no choice. Closing the Tool
    /// keeps it, as `main` keeps a control.
    choice: Signal<String>,
    /// The key typed, `""` for a Tool with none. Kept nowhere, and cleared when
    /// the Tool closes.
    key: Signal<String>,
    run: Callback<()>,
    /// The Tool's saved source, if it saves one.
    saving: Signal<Option<Rc<dyn SavedSource>>>,
    /// The pending write. Replacing or clearing it cancels it.
    writing: Signal<Option<Timeout>>,
}

/// A Tool's pipeline. With `saving`, the source starts as the one saved, and a
/// source that is not blank runs on the first render, so there is no flash of
/// the empty state. `choice` is the option a Tool with a choice starts on,
/// `""` for one with none, unless the Tool saved its choice.
pub(super) fn use_transform(
    compute: Compute,
    choice: &str,
    saving: Option<(Open, &'static str)>,
) -> Transform {
    // Held behind an `Rc`: the hook's value is cloned on every render. The
    // restored text is taken once, to start the signals below, so the Tool
    // does not keep a second copy of the source for as long as it is open.
    let opened = use_hook(|| {
        let (saving, restored, chosen) = match saving.map(|(open, key)| open(key)) {
            Some((saving, restored, chosen)) => (Some(saving), restored, chosen),
            None => (None, String::new(), None),
        };
        let chosen = chosen.unwrap_or_else(|| choice.to_owned());
        Rc::new((saving, RefCell::new(restored), chosen))
    });
    let saving = opened.0.clone();
    // The page being left runs no timer, so it flushes the write the timer
    // would have made. The listener goes with the Tool.
    use_hook(|| {
        Rc::new(
            saving
                .clone()
                .and_then(|saving| on_page_hide(move || saving.flush()).ok()),
        )
    });
    use_drop({
        let saving = saving.clone();
        move || {
            if let Some(saving) = saving {
                saving.flush();
            }
        }
    });
    let mut output = use_signal(|| compute.run(&opened.1.borrow(), &opened.2, ""));
    let source = use_signal(|| opened.1.take());
    let mut waiting = use_signal(Waiting::default);
    let choice = use_signal(|| opened.2.clone());
    let key = use_signal(String::new);
    let run = use_callback(move |()| {
        waiting.write().stale = false;
        output.set(compute.run(&source.peek(), &choice.peek(), &key.peek()));
    });
    Transform {
        source,
        output,
        waiting,
        choice,
        key,
        run,
        saving: use_signal(|| saving),
        writing: use_signal(|| None),
    }
}

impl Transform {
    pub(super) fn source(&self) -> String {
        self.source.cloned()
    }

    pub(super) fn output(&self) -> Output {
        self.output.cloned()
    }

    /// The rows the source on screen ran to: `None` for an error, and while
    /// the source is changed and its run is still to come, when they are of the
    /// one before.
    pub(super) fn settled_output(&self) -> Option<Rc<[Field]>> {
        self.output().ok().filter(|_| !self.waiting.read().stale)
    }

    pub(super) fn choice(&self) -> String {
        self.choice.cloned()
    }

    pub(super) fn key(&self) -> String {
        self.key.cloned()
    }

    /// A choice runs at once, not after the pause a keystroke waits for, and
    /// takes any run still pending with it. A blank source stays the empty
    /// state. A Tool that saves its choice has it saved at once, as `main`'s
    /// `setFieldsImmediate` does: a control is not typed, so there is no burst
    /// of changes to wait out.
    pub(super) fn choose(&mut self, choice: String) {
        self.choice.set(choice);
        self.save_now();
        if trim_js(&self.source.peek()).is_empty() {
            return;
        }
        self.cancel();
        self.run.call(());
    }

    /// A choice that is typed, as `main`'s `setFields` sets one: it runs and is
    /// saved once the user pauses, and only the last of a burst of keystrokes
    /// does. A blank source stays the empty state.
    pub(super) fn choose_later(&mut self, choice: String) {
        self.choice.set(choice);
        self.save_later();
        if !trim_js(&self.source.peek()).is_empty() {
            self.cancel();
            self.run_later();
        }
    }

    /// A blank source shows the empty state at once. Any other runs once the
    /// user pauses, and only the last of a burst of keystrokes runs.
    pub(super) fn input(&mut self, source: String) {
        if self.hold(source) {
            return;
        }
        self.run_later();
    }

    /// A key typed. It runs once the user pauses, as a source does; an empty
    /// one shows the empty state at once, as a blank source does.
    pub(super) fn key_input(&mut self, key: String) {
        let blank = key.is_empty();
        self.key.set(key);
        self.cancel();
        if blank {
            self.run.call(());
        } else {
            self.run_later();
        }
    }

    /// Cancels the run a keystroke waits for.
    fn cancel(&mut self) {
        self.waiting.write().timer = None;
    }

    /// Runs once the user pauses, and only the last of a burst of keystrokes
    /// runs.
    fn run_later(&mut self) {
        let run = self.run;
        match Timeout::start(DEBOUNCE, move || run.call(())) {
            Ok(timeout) => self.waiting.write().timer = Some(timeout),
            // The host has no timers, so it runs at once.
            Err(_) => run.call(()),
        }
    }

    /// The source cannot be edited, which is no input error but is why there
    /// is no output: the status slot says so, whatever the source holds.
    pub(super) fn fail(&mut self, message: String) {
        self.cancel();
        self.output.set(Err(message));
    }

    /// Takes a new source, cancels the run a keystroke waits for and has the
    /// source saved after the pause. A blank one is the empty state; any other
    /// leaves the output stale until it runs. Says whether it was blank.
    pub(super) fn hold(&mut self, source: String) -> bool {
        let blank = trim_js(&source).is_empty();
        self.source.set(source);
        *self.waiting.write() = Waiting {
            timer: None,
            stale: !blank,
        };
        self.save_later();
        if blank {
            self.output.set(Ok(Rc::from([])));
        }
        blank
    }

    /// The reset the frame runs: the source and the key cleared, and the empty
    /// state. The cleared source is saved at once.
    pub(super) fn reset(&mut self) {
        self.key.set(String::new());
        self.input(String::new());
        self.save_now();
    }

    /// [`reset`](Self::reset), and for a Tool whose choice is a `second` input,
    /// clears that too.
    pub(super) fn reset_of(&mut self, second: bool) {
        if second {
            self.choice.set(String::new());
        }
        self.reset();
    }

    /// A source set by the Tool, not typed, as `main`'s `setFieldsImmediate`
    /// sets one: it runs and is saved at once, with no pause for more
    /// keystrokes. A blank one is the empty state.
    pub(super) fn replace(&mut self, source: String) {
        if !self.hold(source) {
            self.run.call(());
        }
        self.save_now();
    }

    /// Writes the source and the choice as they are, without waiting for the
    /// pause.
    fn save_now(&mut self) {
        self.writing.set(None);
        if let Some(saving) = self.saving.peek().as_ref() {
            saving.hold(self.source.peek().clone(), self.choice.peek().clone());
            saving.flush();
        }
    }

    /// Writes the source 300 ms after the last keystroke.
    fn save_later(&mut self) {
        let Some(saving) = self.saving.peek().clone() else {
            return;
        };
        self.writing.set(None);
        saving.hold(self.source.peek().clone(), self.choice.peek().clone());
        let write = saving.clone();
        match Timeout::start(DEBOUNCE, move || write.flush()) {
            Ok(timeout) => self.writing.set(Some(timeout)),
            // The host has no timers, so it writes at once.
            Err(_) => saving.flush(),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::rc::Rc;

    use persist::{MemoryStore, Store};

    use serde::{Deserialize, Serialize};

    use super::super::saved::{Fields, Saving, Stored};
    use super::*;

    /// Where the test component leaves its `Transform`.
    #[derive(Clone, Default)]
    struct Kept(Rc<Cell<Option<Transform>>>);

    const KEY: &str = "csr-dev-tools-test";

    thread_local! {
        /// The store the test's Tool saves in: each test runs on its own thread.
        static STORE: Rc<MemoryStore> = Rc::default();
    }

    fn open_test(key: &'static str) -> Opened {
        let (saving, source, choice) = Saving::<Fields>::open(STORE.with(Rc::clone), key);
        (saving, source, choice)
    }

    /// The option a test's Tool starts on.
    #[derive(Clone, Copy)]
    struct StartsOn(&'static str);

    /// A `Transform` of `compute`, in a mounted component. With `saves`, it
    /// saves its source in [`STORE`] under [`KEY`].
    fn mount_of(compute: Compute, saves: bool) -> (VirtualDom, Transform) {
        mount_on(compute, "", saves)
    }

    /// [`mount_of`] for a Tool that starts on `choice`.
    fn mount_on(compute: Compute, choice: &'static str, saves: bool) -> (VirtualDom, Transform) {
        mount_opening(compute, choice, saves.then_some(open_test))
    }

    /// [`mount_on`] for a Tool that saves with `open`, if it does, under
    /// [`KEY`].
    fn mount_opening(
        compute: Compute,
        choice: &'static str,
        open: Option<Open>,
    ) -> (VirtualDom, Transform) {
        let kept = Kept::default();
        let mut vdom = VirtualDom::new(|| {
            let saving = use_context::<Option<Open>>().map(|open| (open, KEY));
            let StartsOn(choice) = use_context();
            let transform = use_transform(use_context::<Compute>(), choice, saving);
            use_context::<Kept>().0.set(Some(transform));
            rsx! {}
        })
        .with_root_context(kept.clone())
        .with_root_context(compute)
        .with_root_context(StartsOn(choice))
        .with_root_context(open);
        vdom.rebuild_in_place();
        let transform = kept.0.get().unwrap();
        (vdom, transform)
    }

    /// A `fields` Tool that echoes its source.
    fn echo_compute() -> Compute {
        Compute::Fields(|source| Ok(vec![Field::new("Source", source)]))
    }

    fn mount_with(saves: bool) -> (VirtualDom, Transform) {
        mount_of(echo_compute(), saves)
    }

    fn echo() -> (VirtualDom, Transform) {
        mount_with(false)
    }

    /// A `Transform` of `compute`, in a mounted component.
    fn mount(compute: Compute) -> (VirtualDom, Transform) {
        mount_of(compute, false)
    }

    /// What the test's store holds, before the Tool mounts.
    fn saved_in(entries: &[(&str, &str)]) -> Rc<MemoryStore> {
        let store = STORE.with(Rc::clone);
        for (key, text) in entries {
            store.set(key, text).unwrap();
        }
        store
    }

    /// The shell renders on every keystroke, before the run: reading the
    /// output then must not copy every row.
    #[test]
    fn reading_the_output_shares_its_rows_rather_than_copying_them() {
        let (vdom, mut transform) = echo();
        vdom.in_runtime(|| {
            // The host has no timers, so this runs at once.
            transform.input("https://example.com".to_owned());
            let (first, second) = (transform.output(), transform.output());
            assert_eq!(
                first.as_deref().unwrap(),
                [Field::new("Source", "https://example.com")]
            );
            assert!(Rc::ptr_eq(&first.unwrap(), &second.unwrap()));
        });
    }

    /// #703: between a keystroke and its run, the output is of the source
    /// before it, so the note beside the selects must not read it.
    #[test]
    fn the_output_is_settled_only_for_the_source_it_ran_from() {
        let (vdom, mut transform) = echo();
        vdom.in_runtime(|| {
            assert!(transform.settled_output().is_some(), "nothing typed");
            transform.input("a".to_owned());
            assert!(transform.settled_output().is_some(), "run at once here");
            // The host has no timers, so a keystroke's run is held back by hand.
            transform.hold("ab".to_owned());
            assert!(transform.settled_output().is_none(), "the output is of `a`");
            transform.run.call(());
            let rows = transform.settled_output().unwrap();
            assert_eq!(rows.as_ref(), [Field::new("Source", "ab")]);
        });
    }

    #[test]
    fn a_blank_source_is_settled_on_its_empty_output() {
        let (vdom, mut transform) = echo();
        vdom.in_runtime(|| {
            transform.input("a".to_owned());
            transform.hold(String::new());
            assert!(transform.settled_output().unwrap().is_empty());
        });
    }

    /// A `textarea` source holds lines: they reach `compute` as typed, and
    /// only a source of nothing but whitespace is blank.
    #[test]
    fn a_multiline_source_reaches_compute_as_typed() {
        let (vdom, mut transform) = echo();
        vdom.in_runtime(|| {
            transform.input("one\r\n two\n\nthree".to_owned());
            assert_eq!(
                transform.output().unwrap().as_ref(),
                [Field::new("Source", "one\r\n two\n\nthree")]
            );
            transform.input(" \n\t\n ".to_owned());
            assert!(transform.output().unwrap().is_empty());
            assert_eq!(transform.source(), " \n\t\n ");
        });
    }

    /// A `text` Tool that upper-cases its source, or refuses `!`.
    fn shout() -> (VirtualDom, Transform) {
        mount(Compute::Text(|source| {
            if source.contains('!') {
                Err("no shouting".to_owned())
            } else {
                Ok(source.to_uppercase())
            }
        }))
    }

    /// The text is one row, as `compute` returned it: its line breaks and the
    /// spaces at its ends are the Tool's, not the shell's.
    #[test]
    fn the_text_is_one_row_as_compute_returned_it() {
        let (vdom, mut transform) = mount(Compute::Text(|source| Ok(format!("  {source}\n\n"))));
        vdom.in_runtime(|| {
            transform.input("a\nb".to_owned());
            assert_eq!(
                transform.output().unwrap().as_ref(),
                [Field::new("", "  a\nb\n\n")]
            );
        });
    }

    /// The shell renders on every keystroke, before the run: reading a long
    /// text then must not copy it.
    #[test]
    fn reading_the_text_shares_it_rather_than_copying_it() {
        let (vdom, mut transform) = shout();
        vdom.in_runtime(|| {
            transform.input("abc".to_owned());
            let (first, second) = (transform.output().unwrap(), transform.output().unwrap());
            assert_eq!(first[0].value, "ABC");
            assert!(Rc::ptr_eq(&first, &second));
        });
    }

    /// A blank source is the empty state, whatever `compute` would say of
    /// it, and an error leaves no text behind.
    #[test]
    fn a_blank_source_and_an_error_leave_no_text() {
        let (vdom, mut transform) = shout();
        vdom.in_runtime(|| {
            transform.input("abc".to_owned());
            transform.input("  \n ".to_owned());
            assert!(transform.output().unwrap().is_empty());
            transform.input("abc!".to_owned());
            assert_eq!(transform.output().unwrap_err(), "no shouting");
            transform.reset();
            assert!(transform.output().unwrap().is_empty());
            assert_eq!(transform.source(), "");
        });
    }

    /// A source that cannot be edited leaves no output, and the next edit that
    /// can be made runs as it always does.
    #[test]
    fn a_failure_stands_in_for_the_output_until_the_next_run() {
        let (vdom, mut transform) = echo();
        vdom.in_runtime(|| {
            transform.input("https://example.com".to_owned());
            transform.fail("no editor".to_owned());
            assert_eq!(transform.output().unwrap_err(), "no editor");
            assert_eq!(transform.source(), "https://example.com");
            transform.input("https://example.org".to_owned());
            assert_eq!(
                transform.output().unwrap().as_ref(),
                [Field::new("Source", "https://example.org")]
            );
        });
    }

    /// A saved source of a `text` Tool is restored and runs as the one row.
    #[test]
    fn a_saved_source_of_a_text_tool_runs_to_its_one_row() {
        saved_in(&[(KEY, r#"{"source":"abc"}"#)]);
        let (vdom, transform) = mount_of(Compute::Text(|source| Ok(source.to_uppercase())), true);
        vdom.in_runtime(|| {
            assert_eq!(
                transform.output().unwrap().as_ref(),
                [Field::new("", "ABC")]
            );
        });
    }

    /// `useToolFields` seeds from storage once, and a restored source that is
    /// not blank runs on mount.
    #[test]
    fn a_saved_source_is_restored_and_runs_on_the_first_render() {
        let store = saved_in(&[(KEY, r#"{"source":"hello world"}"#)]);
        let (vdom, transform) = mount_with(true);
        vdom.in_runtime(|| {
            assert_eq!(transform.source(), "hello world");
            assert_eq!(
                transform.output().unwrap().as_ref(),
                [Field::new("Source", "hello world")]
            );
        });
        // Reading never writes.
        assert_eq!(store.snapshot()[KEY], r#"{"source":"hello world"}"#);
    }

    #[test]
    fn nothing_saved_starts_empty_and_a_blank_saved_source_shows_the_empty_state() {
        for entries in [&[][..], &[(KEY, r#"{"source":"  "}"#)], &[(KEY, "[1,")]] {
            saved_in(entries);
            let (vdom, transform) = mount_with(true);
            vdom.in_runtime(|| {
                assert!(transform.output().unwrap().is_empty(), "{entries:?}");
            });
        }
    }

    /// The host has no timers, so each keystroke writes at once; the field
    /// the shell does not name stays, as ADR-0032 §1 asks.
    #[test]
    fn typing_saves_the_source_and_keeps_fields_the_shell_does_not_name() {
        let store = saved_in(&[(KEY, r#"{"source":"a","other":[1]}"#)]);
        let (vdom, mut transform) = mount_with(true);
        vdom.in_runtime(|| transform.input("hello\nworld".to_owned()));
        assert_eq!(
            store.snapshot()[KEY],
            r#"{"source":"hello\nworld","other":[1]}"#
        );
    }

    #[test]
    fn reset_saves_the_cleared_source() {
        let store = saved_in(&[(KEY, r#"{"source":"a"}"#)]);
        let (vdom, mut transform) = mount_with(true);
        vdom.in_runtime(|| {
            transform.reset();
            assert_eq!(transform.source(), "");
            assert!(transform.output().unwrap().is_empty());
        });
        assert_eq!(store.snapshot()[KEY], r#"{"source":""}"#);
    }

    /// A write the timer has not made yet is made when the Tool closes: the
    /// host has no timers, so the source is held by hand.
    #[test]
    fn closing_the_tool_writes_the_source_the_timer_had_not() {
        let store = saved_in(&[]);
        let (vdom, transform) = mount_with(true);
        vdom.in_runtime(|| {
            let saving = transform.saving.peek().clone().unwrap();
            saving.hold("typed just before closing".to_owned(), String::new());
        });
        assert!(store.snapshot().is_empty(), "held, not written");
        drop(vdom);
        assert_eq!(
            store.snapshot()[KEY],
            r#"{"source":"typed just before closing"}"#
        );
    }

    /// A source the Tool sets runs and is saved at once, and its previous text
    /// is replaced.
    #[test]
    fn a_source_the_tool_sets_runs_and_is_saved() {
        let store = saved_in(&[(KEY, r#"{"source":"typed","other":[1]}"#)]);
        let (vdom, mut transform) = mount_with(true);
        vdom.in_runtime(|| {
            transform.replace("from the tool".to_owned());
            assert_eq!(transform.source(), "from the tool");
            assert_eq!(
                transform.output().unwrap().as_ref(),
                [Field::new("Source", "from the tool")]
            );
        });
        assert_eq!(
            store.snapshot()[KEY],
            r#"{"source":"from the tool","other":[1]}"#
        );
    }

    /// A source the Tool sets is computed once, though a host with no timers
    /// would run a typed one at once, as it would run this.
    #[test]
    fn a_source_the_tool_sets_is_computed_once() {
        thread_local! {
            static RUNS: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
        }
        let (vdom, mut transform) = mount_of(
            Compute::Fields(|source| {
                RUNS.with(|runs| runs.set(runs.get() + 1));
                Ok(vec![Field::new("Source", source)])
            }),
            false,
        );
        vdom.in_runtime(|| transform.replace("from the tool".to_owned()));
        assert_eq!(RUNS.with(std::cell::Cell::get), 1);
    }

    /// A blank source set by the Tool is the empty state, saved as blank.
    #[test]
    fn a_blank_source_the_tool_sets_is_the_empty_state() {
        let store = saved_in(&[]);
        let (vdom, mut transform) = mount_with(true);
        vdom.in_runtime(|| {
            transform.input("typed".to_owned());
            transform.replace("  ".to_owned());
            assert_eq!(transform.source(), "  ");
            assert!(transform.output().unwrap().is_empty());
        });
        assert_eq!(store.snapshot()[KEY], r#"{"source":"  "}"#);
    }

    /// An error the Tool's source gives shows, as a typed one does.
    #[test]
    fn a_source_the_tool_sets_can_be_an_error() {
        let (vdom, mut transform) = shout();
        vdom.in_runtime(|| {
            transform.replace("abc!".to_owned());
            assert_eq!(transform.output().unwrap_err(), "no shouting");
            transform.replace("abc".to_owned());
            assert_eq!(transform.output().unwrap()[0].value, "ABC");
        });
    }

    #[test]
    fn a_tool_with_no_key_saves_nothing() {
        let store = saved_in(&[]);
        let (vdom, mut transform) = echo();
        vdom.in_runtime(|| transform.input("hello".to_owned()));
        assert!(store.snapshot().is_empty());
    }

    /// A Tool that names the option it was run with, after its source.
    fn tagged() -> (VirtualDom, Transform) {
        mount_on(
            Compute::Chosen(|source, choice| Ok(format!("{source}:{choice}"))),
            "b",
            false,
        )
    }

    #[test]
    fn a_tool_starts_on_its_initial_choice() {
        let (vdom, mut transform) = tagged();
        vdom.in_runtime(|| {
            assert_eq!(transform.choice(), "b");
            transform.input("x".to_owned());
            assert_eq!(transform.output().unwrap()[0].value, "x:b");
        });
    }

    /// The shell shows the choice's label even with nothing to run.
    #[test]
    fn a_choice_with_a_blank_source_changes_only_the_choice() {
        let (vdom, mut transform) = tagged();
        vdom.in_runtime(|| {
            transform.choose("c".to_owned());
            assert_eq!(transform.choice(), "c");
            assert!(transform.output().unwrap().is_empty());
        });
    }

    #[test]
    fn a_choice_reruns_the_source_at_once() {
        let (vdom, mut transform) = tagged();
        vdom.in_runtime(|| {
            transform.input("x".to_owned());
            transform.choose("c".to_owned());
            assert_eq!(transform.output().unwrap()[0].value, "x:c");
        });
    }

    /// The host has no timers, so a typed choice runs at once, as a typed
    /// source does.
    #[test]
    fn a_typed_choice_runs_the_source_and_keeps_the_choice() {
        let (vdom, mut transform) = tagged();
        vdom.in_runtime(|| {
            transform.input("x".to_owned());
            transform.choose_later("c".to_owned());
            assert_eq!(transform.choice(), "c");
            assert_eq!(transform.output().unwrap()[0].value, "x:c");
        });
    }

    #[test]
    fn a_typed_choice_over_a_blank_source_changes_only_the_choice() {
        let (vdom, mut transform) = tagged();
        vdom.in_runtime(|| {
            transform.choose_later("c".to_owned());
            assert_eq!(transform.choice(), "c");
            assert!(transform.output().unwrap().is_empty());
        });
    }

    #[test]
    fn reset_clears_the_source_and_keeps_the_choice() {
        let (vdom, mut transform) = tagged();
        vdom.in_runtime(|| {
            transform.input("x".to_owned());
            transform.choose("c".to_owned());
            transform.reset();
            assert_eq!(transform.source(), "");
            assert!(transform.output().unwrap().is_empty());
            assert_eq!(transform.choice(), "c");
        });
    }

    #[test]
    fn an_error_for_one_choice_is_not_kept_for_the_next() {
        let (vdom, mut transform) = mount_on(
            Compute::Chosen(|_, choice| {
                if choice == "bad" {
                    Err("no".to_owned())
                } else {
                    Ok(choice.to_owned())
                }
            }),
            "bad",
            false,
        );
        vdom.in_runtime(|| {
            transform.input("x".to_owned());
            assert_eq!(transform.output().unwrap_err(), "no");
            transform.choose("good".to_owned());
            assert_eq!(transform.output().unwrap()[0].value, "good");
        });
    }

    /// A saved source runs under the option the Tool starts on.
    #[test]
    fn a_saved_source_runs_under_the_initial_choice() {
        saved_in(&[(KEY, r#"{"source":"x"}"#)]);
        let (vdom, transform) = mount_on(
            Compute::Chosen(|source, choice| Ok(format!("{source}:{choice}"))),
            "b",
            true,
        );
        vdom.in_runtime(|| assert_eq!(transform.output().unwrap()[0].value, "x:b"));
    }

    /// A Tool whose fields hold its choice besides the source: the choice is
    /// what `sort` says.
    #[derive(Default, Deserialize, Serialize)]
    struct Sorted {
        sort: String,
        source: String,
    }

    impl Stored for Sorted {
        fn restored(self) -> (String, Option<String>) {
            let choice = (!self.sort.is_empty()).then_some(self.sort);
            (self.source, choice)
        }

        fn of(source: &str, choice: &str) -> Self {
            Self {
                sort: choice.to_owned(),
                source: source.to_owned(),
            }
        }
    }

    fn open_sorted(key: &'static str) -> Opened {
        let (saving, source, choice) = Saving::<Sorted>::open(STORE.with(Rc::clone), key);
        (saving, source, choice)
    }

    /// A Tool that saves its choice with its source, and starts on `az`.
    fn mount_sorted() -> (VirtualDom, Transform) {
        mount_opening(
            Compute::Chosen(|source, choice| Ok(format!("{source}:{choice}"))),
            "az",
            Some(open_sorted),
        )
    }

    /// The saved choice is the one the Tool opens on, and it runs under it.
    #[test]
    fn a_saved_choice_is_the_one_the_tool_opens_on() {
        let store = saved_in(&[(KEY, r#"{"sort":"za","source":"x"}"#)]);
        let (vdom, transform) = mount_sorted();
        vdom.in_runtime(|| {
            assert_eq!(transform.choice(), "za");
            assert_eq!(transform.output().unwrap()[0].value, "x:za");
        });
        // Reading never writes.
        assert_eq!(store.snapshot()[KEY], r#"{"sort":"za","source":"x"}"#);
    }

    /// A Tool whose choice was never saved opens on its initial one.
    #[test]
    fn no_saved_choice_opens_on_the_initial_one() {
        saved_in(&[(KEY, r#"{"source":"x"}"#)]);
        let (vdom, transform) = mount_sorted();
        vdom.in_runtime(|| assert_eq!(transform.choice(), "az"));
    }

    /// The host has no timers, so each choice writes at once.
    #[test]
    fn a_choice_is_saved_with_the_source() {
        let store = saved_in(&[(KEY, r#"{"sort":"az","source":"x"}"#)]);
        let (vdom, mut transform) = mount_sorted();
        vdom.in_runtime(|| transform.choose("za".to_owned()));
        assert_eq!(store.snapshot()[KEY], r#"{"sort":"za","source":"x"}"#);
    }

    /// A choice made over a blank source is saved too: it is a control, and
    /// the Tool keeps it.
    #[test]
    fn a_choice_over_a_blank_source_is_saved() {
        let store = saved_in(&[]);
        let (vdom, mut transform) = mount_sorted();
        vdom.in_runtime(|| transform.choose("za".to_owned()));
        assert_eq!(store.snapshot()[KEY], r#"{"sort":"za","source":""}"#);
    }

    /// Typing saves the choice it was typed under.
    #[test]
    fn typing_saves_the_source_beside_the_choice() {
        let store = saved_in(&[(KEY, r#"{"sort":"za","source":""}"#)]);
        let (vdom, mut transform) = mount_sorted();
        vdom.in_runtime(|| transform.input("b\na".to_owned()));
        assert_eq!(store.snapshot()[KEY], r#"{"sort":"za","source":"b\na"}"#);
    }

    /// A typed choice is saved with the source, over a blank one too.
    #[test]
    fn a_typed_choice_is_saved_with_the_source() {
        let store = saved_in(&[(KEY, r#"{"sort":"az","source":"x"}"#)]);
        let (vdom, mut transform) = mount_sorted();
        vdom.in_runtime(|| transform.choose_later("za".to_owned()));
        assert_eq!(store.snapshot()[KEY], r#"{"sort":"za","source":"x"}"#);
    }

    /// Reset clears the source and keeps the choice, in storage as on screen.
    #[test]
    fn reset_saves_the_cleared_source_and_keeps_the_choice() {
        let store = saved_in(&[(KEY, r#"{"sort":"za","source":"x"}"#)]);
        let (vdom, mut transform) = mount_sorted();
        vdom.in_runtime(|| transform.reset());
        assert_eq!(store.snapshot()[KEY], r#"{"sort":"za","source":""}"#);
    }

    /// A Tool that saves only its source writes nothing for a choice.
    #[test]
    fn a_tool_that_saves_only_its_source_writes_no_choice() {
        let store = saved_in(&[(KEY, r#"{"source":"x"}"#)]);
        let (vdom, mut transform) = mount_on(
            Compute::Chosen(|source, choice| Ok(format!("{source}:{choice}"))),
            "az",
            true,
        );
        vdom.in_runtime(|| transform.choose("za".to_owned()));
        assert_eq!(store.snapshot()[KEY], r#"{"source":"x"}"#);
    }

    /// A Tool with a key, which names what it was run with.
    fn keyed() -> (VirtualDom, Transform) {
        mount_on(
            Compute::Keyed(|source, key, [first, second]| {
                Ok(format!("{source}|{key}|{first}|{second}"))
            }),
            "a\u{1f}b",
            false,
        )
    }

    /// The key is a second required input: until it is typed the output is
    /// the empty state, not an error, whatever the source holds.
    #[test]
    fn a_tool_with_a_key_waits_for_the_key() {
        let (vdom, mut transform) = keyed();
        vdom.in_runtime(|| {
            transform.input("message".to_owned());
            assert!(transform.output().unwrap().is_empty());
            transform.key_input("secret".to_owned());
            assert_eq!(transform.key(), "secret");
            assert_eq!(transform.output().unwrap()[0].value, "message|secret|a|b");
        });
    }

    #[test]
    fn a_key_with_a_blank_source_is_the_empty_state() {
        let (vdom, mut transform) = keyed();
        vdom.in_runtime(|| {
            transform.key_input("secret".to_owned());
            assert!(transform.output().unwrap().is_empty());
            transform.input("  ".to_owned());
            assert!(transform.output().unwrap().is_empty());
        });
    }

    /// `main` runs the Tool for any key that is not empty: a space is one.
    #[test]
    fn a_key_of_a_space_is_a_key() {
        let (vdom, mut transform) = keyed();
        vdom.in_runtime(|| {
            transform.input("m".to_owned());
            transform.key_input(" ".to_owned());
            assert_eq!(transform.output().unwrap()[0].value, "m| |a|b");
        });
    }

    #[test]
    fn emptying_the_key_clears_the_output_at_once() {
        let (vdom, mut transform) = keyed();
        vdom.in_runtime(|| {
            transform.input("m".to_owned());
            transform.key_input("k".to_owned());
            assert_eq!(transform.output().unwrap()[0].value, "m|k|a|b");
            transform.key_input(String::new());
            assert!(transform.output().unwrap().is_empty());
        });
    }

    #[test]
    fn a_choice_runs_with_the_key_and_waits_for_one() {
        let (vdom, mut transform) = keyed();
        vdom.in_runtime(|| {
            transform.input("m".to_owned());
            transform.choose("c\u{1f}d".to_owned());
            assert!(transform.output().unwrap().is_empty());
            transform.key_input("k".to_owned());
            assert_eq!(transform.output().unwrap()[0].value, "m|k|c|d");
            transform.choose("e\u{1f}f".to_owned());
            assert_eq!(transform.output().unwrap()[0].value, "m|k|e|f");
        });
    }

    /// Closing the Tool clears the key with the source, and keeps the choice.
    #[test]
    fn reset_clears_the_key_with_the_source_and_keeps_the_choice() {
        let (vdom, mut transform) = keyed();
        vdom.in_runtime(|| {
            transform.input("m".to_owned());
            transform.key_input("k".to_owned());
            transform.choose("c\u{1f}d".to_owned());
            transform.reset();
            assert_eq!(transform.key(), "");
            assert_eq!(transform.source(), "");
            assert!(transform.output().unwrap().is_empty());
            assert_eq!(transform.choice(), "c\u{1f}d");
            transform.input("m".to_owned());
            assert!(transform.output().unwrap().is_empty());
        });
    }

    /// A Tool with no key ignores the one it is never given.
    #[test]
    fn a_tool_with_no_key_runs_without_one() {
        let (vdom, mut transform) = echo();
        vdom.in_runtime(|| {
            transform.input("x".to_owned());
            assert_eq!(transform.key(), "");
            assert!(!transform.output().unwrap().is_empty());
        });
    }
    /// A Tool with a second input, held as its choice, saved with the source
    /// (`Sorted`'s `sort` stands in for the second input's field).
    fn second() -> (VirtualDom, Transform) {
        mount_opening(
            Compute::Second(|source, second| Ok(format!("{source}|{second}"))),
            "",
            Some(open_sorted),
        )
    }

    /// Either input blank is the empty state, not an error, for the source and
    /// for the second input alike.
    #[test]
    fn a_tool_with_a_second_input_waits_for_both() {
        let (vdom, mut transform) = second();
        vdom.in_runtime(|| {
            transform.input("data".to_owned());
            assert!(transform.output().unwrap().is_empty());
            transform.choose_later("schema".to_owned());
            assert_eq!(transform.output().unwrap()[0].value, "data|schema");
            transform.choose_later("  \n".to_owned());
            assert!(transform.output().unwrap().is_empty());
            transform.choose_later("again".to_owned());
            transform.input(String::new());
            assert!(transform.output().unwrap().is_empty());
        });
    }

    /// A second input typed is run and saved once the user pauses, with the
    /// source; the host has no timers, so both happen at once.
    #[test]
    fn a_second_input_is_saved_with_the_source() {
        let store = saved_in(&[(KEY, r#"{"sort":"s","source":"d"}"#)]);
        let (vdom, mut transform) = second();
        vdom.in_runtime(|| {
            assert_eq!(transform.choice(), "s");
            assert_eq!(transform.output().unwrap()[0].value, "d|s");
            transform.choose_later("t".to_owned());
            assert_eq!(transform.output().unwrap()[0].value, "d|t");
        });
        assert_eq!(store.snapshot()[KEY], r#"{"sort":"t","source":"d"}"#);
    }

    /// Reset clears the second input with the source, and saves both cleared.
    #[test]
    fn reset_clears_the_second_input_with_the_source() {
        let store = saved_in(&[(KEY, r#"{"sort":"s","source":"d"}"#)]);
        let (vdom, mut transform) = second();
        vdom.in_runtime(|| {
            transform.reset_of(true);
            assert_eq!(transform.source(), "");
            assert_eq!(transform.choice(), "");
            assert!(transform.output().unwrap().is_empty());
        });
        assert_eq!(store.snapshot()[KEY], r#"{"sort":"","source":""}"#);
        vdom.in_runtime(|| {
            transform.input("d".to_owned());
            assert!(transform.output().unwrap().is_empty());
        });
    }

    /// A first input restored with no second one is waiting, not wrong.
    #[test]
    fn a_saved_source_with_no_second_input_opens_on_the_empty_state() {
        saved_in(&[(KEY, r#"{"source":"d"}"#)]);
        let (vdom, transform) = second();
        vdom.in_runtime(|| {
            assert_eq!(transform.source(), "d");
            assert!(transform.output().unwrap().is_empty());
        });
    }
}
