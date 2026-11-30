//! The Tool computation pipeline as the shell uses it: the source, and the
//! output it runs to 300 ms after the last keystroke (`docs/ux/README.md` →
//! "Run timing").

use std::time::Duration;

use dioxus::prelude::*;
use platform::timers::Timeout;

use crate::components::field_list::Field;
use crate::text::trim_js;

const DEBOUNCE: Duration = Duration::from_millis(300);

type Compute = fn(&str) -> Result<Vec<Field>, String>;

/// The source the user typed and what it ran to. `Ok` and no rows is the
/// empty state.
#[derive(Clone, Copy)]
pub(super) struct Transform {
    source: Signal<String>,
    output: Signal<Result<Vec<Field>, String>>,
    /// The pending run. Replacing or clearing it cancels it.
    pending: Signal<Option<Timeout>>,
    run: Callback<()>,
}

pub(super) fn use_transform(compute: Compute) -> Transform {
    let source = use_signal(String::new);
    let mut output = use_signal(|| Ok(Vec::new()));
    let pending = use_signal(|| None);
    let run = use_callback(move |()| output.set(compute(&source.peek())));
    Transform {
        source,
        output,
        pending,
        run,
    }
}

impl Transform {
    pub(super) fn source(&self) -> String {
        self.source.cloned()
    }

    pub(super) fn output(&self) -> Result<Vec<Field>, String> {
        self.output.cloned()
    }

    /// A blank source shows the empty state at once. Any other runs once the
    /// user pauses, and only the last of a burst of keystrokes runs.
    pub(super) fn input(&mut self, source: String) {
        let blank = trim_js(&source).is_empty();
        self.source.set(source);
        self.pending.set(None);
        if blank {
            self.output.set(Ok(Vec::new()));
            return;
        }
        let run = self.run;
        match Timeout::start(DEBOUNCE, move || run.call(())) {
            Ok(timeout) => self.pending.set(Some(timeout)),
            // The host has no timers, so it runs at once.
            Err(_) => run.call(()),
        }
    }

    /// The reset the frame runs: the source cleared, and the empty state.
    pub(super) fn reset(&mut self) {
        self.input(String::new());
    }
}
