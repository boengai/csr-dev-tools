//! The Tool computation pipeline as the comparator shell uses it: the two
//! texts, and the diff they run to 300 ms after the last keystroke
//! (`docs/ux/README.md` → "Run timing"). The texts are restored on mount and
//! written 300 ms after typing stops.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use dioxus::prelude::*;
use platform::events::on_page_hide;
use platform::timers::Timeout;

use super::diff::Diff;
use super::saved::{Fields, Saving};
use crate::text::trim_js;

pub(super) const DEBOUNCE: Duration = Duration::from_millis(300);

/// What a Tool compares with: the original text and the modified one, to a diff
/// or the reason there is none.
pub(super) type Compute = fn(&str, &str) -> Result<Diff, String>;

/// Opens the texts saved under a key.
pub(super) type Open = fn(&'static str) -> (Rc<Saving>, Fields);

/// What the texts ran to. `Ok(None)` is the empty state. The diff is shared, so
/// reading it, as the shell does on every keystroke, copies none of it.
pub(super) type Output = Result<Option<Rc<Diff>>, String>;

/// Two texts that are both blank have no diff: `main`'s `isEmpty`.
fn blank(original: &str, modified: &str) -> bool {
    trim_js(original).is_empty() && trim_js(modified).is_empty()
}

fn run_of(compute: Compute, original: &str, modified: &str) -> Output {
    if blank(original, modified) {
        return Ok(None);
    }
    compute(original, modified).map(|diff| Some(Rc::new(diff)))
}

/// The texts the user typed and what they ran to.
#[derive(Clone, Copy, PartialEq)]
pub(super) struct Compare {
    original: Signal<String>,
    modified: Signal<String>,
    output: Signal<Output>,
    /// Why a text cannot be edited, if one cannot: the Tool has no diff to show
    /// while it holds, whatever is typed in the other.
    fault: Signal<Option<String>>,
    /// The pending run. Replacing or clearing it cancels it.
    pending: Signal<Option<Timeout>>,
    run: Callback<()>,
    saving: Signal<Rc<Saving>>,
    /// The pending write. Replacing or clearing it cancels it.
    writing: Signal<Option<Timeout>>,
}

/// A Tool's pipeline. The texts start as the ones saved, and texts that are not
/// both blank run on the first render, so there is no flash of the empty state.
pub(super) fn use_compare(compute: Compute, open: Open, key: &'static str) -> Compare {
    // The restored texts are taken once, to start the signals below, so the
    // Tool does not keep a second copy of them for as long as it is open.
    let opened = use_hook(|| {
        let (saving, fields) = open(key);
        Rc::new((saving, RefCell::new((fields.original, fields.modified))))
    });
    let saving = opened.0.clone();
    // The page being left runs no timer, so it flushes the write the timer
    // would have made. The listener goes with the Tool.
    use_hook(|| {
        let saving = saving.clone();
        Rc::new(on_page_hide(move || saving.flush()).ok())
    });
    use_drop({
        let saving = saving.clone();
        move || saving.flush()
    });
    let output = use_signal(|| {
        let (original, modified) = &*opened.1.borrow();
        run_of(compute, original, modified)
    });
    let (original, modified) = opened.1.take();
    let original = use_signal(|| original);
    let modified = use_signal(|| modified);
    let run = use_callback(move |()| {
        let mut output = output;
        output.set(run_of(compute, &original.peek(), &modified.peek()));
    });
    Compare {
        original,
        modified,
        output,
        fault: use_signal(|| None),
        pending: use_signal(|| None),
        run,
        saving: use_signal(|| saving),
        writing: use_signal(|| None),
    }
}

impl Compare {
    pub(super) fn original(&self) -> String {
        self.original.cloned()
    }

    pub(super) fn modified(&self) -> String {
        self.modified.cloned()
    }

    pub(super) fn output(&self) -> Output {
        self.output.cloned()
    }

    pub(super) fn type_original(&mut self, text: String) {
        self.original.set(text);
        self.typed();
    }

    pub(super) fn type_modified(&mut self, text: String) {
        self.modified.set(text);
        self.typed();
    }

    /// Texts that are both blank show the empty state at once. Any others run
    /// once the user pauses, and only the last of a burst of keystrokes runs.
    /// Either way they are written once the user pauses.
    fn typed(&mut self) {
        self.pending.set(None);
        self.save_later();
        // The text is kept, as the user typed it, but is not compared: a diff
        // with a text that cannot be edited would hide why there is none.
        if self.fault.peek().is_some() {
            return;
        }
        if blank(&self.original.peek(), &self.modified.peek()) {
            self.output.set(Ok(None));
            return;
        }
        let run = self.run;
        match Timeout::start(DEBOUNCE, move || run.call(())) {
            Ok(timeout) => self.pending.set(Some(timeout)),
            // The host has no timers, so it runs at once.
            Err(_) => run.call(()),
        }
    }

    /// A text cannot be edited, which is no input error but is why there is no
    /// diff: the status slot says so, whatever the texts hold.
    pub(super) fn fail(&mut self, message: String) {
        self.pending.set(None);
        self.fault.set(Some(message.clone()));
        self.output.set(Err(message));
    }

    /// The reset the frame runs: both texts cleared and written at once, and
    /// the empty state.
    pub(super) fn reset(&mut self) {
        self.original.set(String::new());
        self.modified.set(String::new());
        self.pending.set(None);
        // An editor that failed still has not mounted.
        self.output
            .set(self.fault.peek().clone().map_or(Ok(None), Err));
        self.writing.set(None);
        let saving = self.saving.peek().clone();
        saving.hold(String::new(), String::new());
        saving.flush();
    }

    /// Writes the texts 300 ms after the last keystroke.
    fn save_later(&mut self) {
        let saving = self.saving.peek().clone();
        // Replacing the pending write cancels it.
        self.writing.set(None);
        let timeout =
            saving.hold_for_later(self.original.peek().clone(), self.modified.peek().clone());
        self.writing.set(timeout);
    }
}
