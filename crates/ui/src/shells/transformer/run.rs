//! The Tool computation pipeline as the shell uses it: the source, and the
//! output it runs to 300 ms after the last keystroke (`docs/ux/README.md` →
//! "Run timing").

use std::rc::Rc;
use std::time::Duration;

use dioxus::prelude::*;
use platform::timers::Timeout;

use crate::components::field_list::Field;
use crate::text::trim_js;

const DEBOUNCE: Duration = Duration::from_millis(300);

type Compute = fn(&str) -> Result<Vec<Field>, String>;

/// What the source ran to. The rows are shared, so reading them, as the shell
/// does on every keystroke, copies none of them.
pub(super) type Output = Result<Rc<[Field]>, String>;

/// The source the user typed and what it ran to. `Ok` and no rows is the
/// empty state.
#[derive(Clone, Copy, PartialEq)]
pub(super) struct Transform {
    source: Signal<String>,
    output: Signal<Output>,
    /// The pending run. Replacing or clearing it cancels it.
    pending: Signal<Option<Timeout>>,
    run: Callback<()>,
}

pub(super) fn use_transform(compute: Compute) -> Transform {
    let source = use_signal(String::new);
    let mut output = use_signal(|| Ok(Rc::from([])));
    let pending = use_signal(|| None);
    let run = use_callback(move |()| output.set(compute(&source.peek()).map(Rc::from)));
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

    pub(super) fn output(&self) -> Output {
        self.output.cloned()
    }

    /// A blank source shows the empty state at once. Any other runs once the
    /// user pauses, and only the last of a burst of keystrokes runs.
    pub(super) fn input(&mut self, source: String) {
        let blank = trim_js(&source).is_empty();
        self.source.set(source);
        self.pending.set(None);
        if blank {
            self.output.set(Ok(Rc::from([])));
            return;
        }
        let run = self.run;
        match Timeout::start(DEBOUNCE, move || run.call(())) {
            Ok(timeout) => self.pending.set(Some(timeout)),
            // The host has no timers, so it runs at once.
            Err(_) => run.call(()),
        }
    }

    /// The source cannot be edited, which is no input error but is why there
    /// is no output: the status slot says so, whatever the source holds.
    pub(super) fn fail(&mut self, message: String) {
        self.pending.set(None);
        self.output.set(Err(message));
    }

    /// The reset the frame runs: the source cleared, and the empty state.
    pub(super) fn reset(&mut self) {
        self.input(String::new());
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::rc::Rc;

    use super::*;

    /// Where the test component leaves its `Transform`.
    #[derive(Clone, Default)]
    struct Kept(Rc<Cell<Option<Transform>>>);

    /// A `Transform` that echoes its source, in a mounted component.
    fn mount() -> (VirtualDom, Transform) {
        let kept = Kept::default();
        let mut vdom = VirtualDom::new(|| {
            let transform = use_transform(|source| Ok(vec![Field::new("Source", source)]));
            use_context::<Kept>().0.set(Some(transform));
            rsx! {}
        })
        .with_root_context(kept.clone());
        vdom.rebuild_in_place();
        let transform = kept.0.get().unwrap();
        (vdom, transform)
    }

    /// The shell renders on every keystroke, before the run: reading the
    /// output then must not copy every row.
    #[test]
    fn reading_the_output_shares_its_rows_rather_than_copying_them() {
        let (vdom, mut transform) = mount();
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

    /// A `textarea` source holds lines: they reach `compute` as typed, and
    /// only a source of nothing but whitespace is blank.
    #[test]
    fn a_multiline_source_reaches_compute_as_typed() {
        let (vdom, mut transform) = mount();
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

    /// A source that cannot be edited leaves no output, and the next edit that
    /// can be made runs as it always does.
    #[test]
    fn a_failure_stands_in_for_the_output_until_the_next_run() {
        let (vdom, mut transform) = mount();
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
}
