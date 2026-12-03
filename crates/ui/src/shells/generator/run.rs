//! The Generator pipeline as the shell uses it: the options, and the output
//! they last generated. A `random` run happens when the dialog opens, when an
//! option changes and when Generate is pressed (`docs/ux/generator.md`).

use std::cell::RefCell;
use std::rc::Rc;

use dioxus::prelude::*;

use registry::StorageKey;

use super::props::{Edit, Options};
use super::saved::{Open, Saving};

/// What the options last generated, or why they generated nothing. `None`
/// before the first run and after the dialog closes: there is no output to
/// show. The value is shared, so reading it, as the shell does on every
/// change, copies none of it. `T` is what the Tool makes: the rows of a `list`
/// output, the text of a `text` one.
pub(super) type Output<T> = Option<Result<Rc<T>, String>>;

/// The options, and what they last generated.
pub(super) struct Generator<O, T> {
    options: Signal<O>,
    output: Signal<Output<T>>,
    generate: fn(&O) -> Result<T, String>,
    saving: Signal<Rc<Saving<O>>>,
}

// Not derived: a derive would ask `O` and `T` themselves to be `Copy`, and a
// `Signal` is.
impl<O: 'static, T: 'static> Clone for Generator<O, T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<O: 'static, T: 'static> Copy for Generator<O, T> {}

/// A Tool's pipeline, from the function that generates and the key it saves
/// under. It starts on the options saved, and generates nothing until the
/// dialog opens.
pub(super) fn use_generator<O: Options, T: 'static>(
    generate: fn(&O) -> Result<T, String>,
    key: StorageKey,
    open: Open,
) -> Generator<O, T> {
    // The restored options are taken once, to start the signal below, so the
    // Tool does not keep a second copy for as long as it is open.
    let opened = use_hook(|| {
        let (saving, options) = Saving::<O>::open(open(), key);
        Rc::new((saving, RefCell::new(options)))
    });
    let saving = opened.0.clone();
    Generator {
        options: use_signal(|| opened.1.take()),
        output: use_signal(|| None),
        generate,
        saving: use_signal(|| saving),
    }
}

/// [`use_generator`], with the two callbacks a shell hands out: the setter it
/// gives the Tool's options, and the one that generates.
pub(super) fn use_shell<O: Options, T: 'static>(
    generate: fn(&O) -> Result<T, String>,
    key: StorageKey,
    open: Open,
) -> (Generator<O, T>, Callback<Edit<O>>, Callback<()>) {
    let mut generator = use_generator(generate, key, open);
    let set_options = use_callback(move |edit: Edit<O>| generator.set_options(edit));
    let generate = use_callback(move |()| generator.generate());
    (generator, set_options, generate)
}

impl<O: Options, T: 'static> Generator<O, T> {
    pub(super) fn options(&self) -> O {
        self.options.cloned()
    }

    pub(super) fn output(&self) -> Output<T> {
        self.output.cloned()
    }

    /// What to draw: the output, or the reason there is none. An error is never
    /// drawn beside a stale output, which would read as valid.
    pub(super) fn shown(&self) -> (Rc<T>, Option<String>)
    where
        T: Default,
    {
        match self.output() {
            Some(Ok(output)) => (output, None),
            Some(Err(error)) => (Rc::default(), Some(error)),
            None => (Rc::default(), None),
        }
    }

    /// Generates from the options now, whatever came before: the dialog
    /// opening and Generate. `peek`: running must not come to subscribe to the
    /// options.
    pub(super) fn generate(&mut self) {
        let made = (self.generate)(&self.options.peek()).map(Rc::new);
        self.output.set(Some(made));
    }

    /// Changes the options in use, `main`'s `setFieldsImmediate`: the result is
    /// saved at once, and the Tool generates again.
    pub(super) fn set_options(&mut self, edit: Edit<O>) {
        if self.apply(edit) {
            self.commit();
        }
    }

    /// Runs `edit` on the options in use, not on the ones that were drawn, and
    /// says whether it changed them. An edit that leaves the options as they
    /// are changes nothing: a slider's number box sets the value it already
    /// holds when it loses focus, and that must not replace what was generated.
    pub(super) fn apply(&mut self, edit: Edit<O>) -> bool {
        let mut options = self.options.peek().clone();
        edit(&mut options);
        if *self.options.peek() == options {
            return false;
        }
        self.options.set(options);
        true
    }

    /// Saves the options in use and generates from them.
    pub(super) fn commit(&mut self) {
        self.saving.peek().write(&self.options.peek());
        self.generate();
    }

    /// The options in use, without coming to subscribe to them.
    pub(super) fn peek_options(&self) -> O {
        self.options.peek().clone()
    }

    /// Where the options are saved.
    pub(super) fn saving(&self) -> Rc<Saving<O>> {
        self.saving.peek().clone()
    }

    /// The dialog closing: the output goes, so reopening never shows it, and
    /// the options stay.
    pub(super) fn clear(&mut self) {
        self.output.set(None);
    }
}
