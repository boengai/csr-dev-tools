//! The Codec pipeline as the shell uses it: the open mode, its source, and
//! the output the source runs to 300 ms after the last keystroke
//! (`docs/ux/README.md` → "Run timing"). A mode switch runs at once.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use dioxus::prelude::*;
use platform::timers::Timeout;

use super::mode::{CodecProps, Convert, Convertible, Mode};
use super::saved::{Open, Saving};
use crate::text::trim_js;

const DEBOUNCE: Duration = Duration::from_millis(300);

/// What the source ran to. `Ok` and no text is the empty state. The text is
/// shared, so reading it, as the shell does on every keystroke, copies none of
/// it.
pub(super) type Output = Result<Rc<str>, String>;

/// The mode that is open, its source, and what the source ran to.
#[derive(Clone, Copy)]
pub(super) struct Codec<F: Convertible = Convert> {
    modes: &'static [Mode<F>],
    /// The place of the open mode in `modes`.
    mode: Signal<usize>,
    source: Signal<String>,
    /// The value of the Tool's control, `""` for a Tool with none. It is
    /// held for as long as the Tool is open, over a mode switch and a reset.
    control: Signal<String>,
    output: Signal<Output>,
    /// The pending run. Replacing or clearing it cancels it.
    pending: Signal<Option<Timeout>>,
    /// The source cannot be edited: what the status slot says is the only
    /// output there is, and a choice does not replace it.
    failed: Signal<bool>,
    run: Callback<()>,
    saving: Signal<Rc<Saving<F>>>,
}

impl<F: Convertible> PartialEq for Codec<F> {
    fn eq(&self, other: &Self) -> bool {
        (self.mode, self.source, self.control, self.output)
            == (other.mode, other.source, other.control, other.output)
            && (self.pending, self.failed, self.run, self.saving)
                == (other.pending, other.failed, other.run, other.saving)
            && std::ptr::eq(self.modes, other.modes)
    }
}

/// What a source runs to in `mode`, given the control's value. A blank one is
/// the empty state.
fn output_of<F: Convertible>(mode: &Mode<F>, source: &str, control: &str) -> Output {
    if trim_js(source).is_empty() {
        Ok(Rc::from(""))
    } else {
        mode.convert.run(source, control).map(Rc::from)
    }
}

/// A Tool's pipeline. It opens in the mode saved, with the source saved for
/// it, and a source that is not blank runs on the first render, so there is no
/// flash of the empty state. A Tool with a control starts on `control`.
pub(super) fn use_codec<F: Convertible>(
    props: CodecProps<F>,
    open: Open,
    control: &str,
) -> Codec<F> {
    let CodecProps {
        mode_key, modes, ..
    } = props;
    // The restored text is taken once, to start the source below, so the Tool
    // does not keep a second copy of it for as long as it is open.
    let opened = use_hook(|| {
        let (saving, place, source) = Saving::open(open(), mode_key, modes);
        Rc::new((saving, place, RefCell::new(source)))
    });
    let (saving, place) = (opened.0.clone(), opened.1);
    let control = use_signal(|| control.to_owned());
    let mut output = use_signal(|| output_of(&modes[place], &opened.2.borrow(), &control.peek()));
    let source = use_signal(|| opened.2.take());
    let mode = use_signal(|| place);
    let run = use_callback(move |()| {
        output.set(output_of(
            &modes[*mode.peek()],
            &source.peek(),
            &control.peek(),
        ));
    });
    Codec {
        modes,
        mode,
        source,
        control,
        output,
        pending: use_signal(|| None),
        failed: use_signal(|| false),
        run,
        saving: use_signal(|| saving),
    }
}

impl<F: Convertible> Codec<F> {
    pub(super) fn mode(&self) -> usize {
        self.mode.cloned()
    }

    pub(super) fn source(&self) -> String {
        self.source.cloned()
    }

    pub(super) fn output(&self) -> Output {
        self.output.cloned()
    }

    pub(super) fn control(&self) -> String {
        self.control.cloned()
    }

    /// The control's value is `value`: the source runs under it at once, and
    /// any run still pending is dropped, `main`'s `recompute`. A blank source
    /// stays the empty state, and a source that cannot be edited keeps the
    /// status that says so.
    pub(super) fn choose(&mut self, value: String) {
        self.control.set(value);
        if *self.failed.peek() {
            return;
        }
        self.pending.set(None);
        self.run.call(());
    }

    /// A source typed is saved at once. A blank one shows the empty state at
    /// once. Any other runs once the user pauses, and only the last of a burst
    /// of keystrokes runs.
    pub(super) fn input(&mut self, source: String) {
        self.saving.peek().write_source(*self.mode.peek(), &source);
        let blank = trim_js(&source).is_empty();
        self.source.set(source);
        self.failed.set(false);
        self.pending.set(None);
        if blank {
            self.output.set(Ok(Rc::from("")));
            return;
        }
        let run = self.run;
        match Timeout::start(DEBOUNCE, move || run.call(())) {
            Ok(timeout) => self.pending.set(Some(timeout)),
            // The host has no timers, so it runs at once.
            Err(_) => run.call(()),
        }
    }

    /// Opens the mode at `place`: it is saved as the open one, its own saved
    /// source comes back, and the Tool runs at once, `main`'s
    /// `setFieldsImmediate`.
    pub(super) fn switch(&mut self, place: usize) {
        if place == *self.mode.peek() {
            return;
        }
        let saving = self.saving.peek().clone();
        saving.write_mode(place);
        // The mode has an editor of its own, which may mount.
        self.failed.set(false);
        self.pending.set(None);
        self.mode.set(place);
        let source = saving.read_source(place);
        self.output
            .set(output_of(&self.modes[place], &source, &self.control.peek()));
        self.source.set(source);
    }

    /// The reset the frame runs: the source cleared, and the empty state. The
    /// mode stays, and so does what is saved: the next time the Tool opens it
    /// shows what was saved, as on `main`.
    pub(super) fn reset(&mut self) {
        self.pending.set(None);
        self.source.set(String::new());
        self.output.set(Ok(Rc::from("")));
    }

    /// The source cannot be edited, which is no input error but is why there
    /// is no output: the status slot says so, whatever the source holds.
    pub(super) fn fail(&mut self, message: String) {
        self.failed.set(true);
        self.pending.set(None);
        self.output.set(Err(message));
    }
}
