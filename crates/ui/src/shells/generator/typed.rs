//! The options a person types, `main`'s `setOptionsDebounced`: the live shell
//! with a second setter. What is typed is in the options at once, so the box
//! shows it and a change made before the pause composes with it. The save and
//! the run wait 300 ms after the last keystroke, as `main`'s `useToolFields`
//! waits (`docs/ux/README.md` → "Run timing"). Only a Tool that types an
//! option comes here, so the other Tools' modules hold none of it.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use dioxus::prelude::*;
use platform::events::on_page_hide;
use platform::timers::Timeout;
use registry::StorageKey;

use super::frame::live_frame;
use super::image::{LiveTypedImageProps, Picture};
use super::picture::image_output;
use super::props::{
    DrawTypedOptions, Edit, LiveProps, LiveTypedSwatchesProps, LiveTypedTextProps, Options,
    Swatches,
};
use super::run::{Generator, use_generator};
use super::saved::{Open, Saving, ShellProps, open_local};
use super::swatches::swatches_output;
use crate::entry::{Generator as GeneratorLayout, ToolView};
use crate::shells::text_output::text_block;

const PAUSE: Duration = Duration::from_millis(300);

impl ToolView<GeneratorLayout> {
    /// A Generator Tool's view for a `live` run and a `text` output, with an
    /// option that is typed. Saved, run and dropped as `generator_live_text`'s
    /// is, except that a typed change saves and runs after the pause.
    pub fn generator_live_typed_text<O: Options>(tool: LiveTypedTextProps<O>) -> Self {
        Self::new(rsx! {
            TypedTextShell::<O> { tool, open: open_local as Open }
        })
    }

    /// A Generator Tool's view for a `live` run and a `swatches` output, with
    /// an option that is typed: saved, run and dropped as
    /// `generator_live_typed_text`'s is.
    pub fn generator_live_typed_swatches<O: Options>(tool: LiveTypedSwatchesProps<O>) -> Self {
        Self::new(rsx! {
            TypedSwatchesShell::<O> { tool, open: open_local as Open }
        })
    }

    /// A Generator Tool's view for a `live` run and an `image` output, with an
    /// option that is typed: saved, run and dropped as
    /// `generator_live_typed_text`'s is. `generate` is not async: the files are
    /// built when a Download is pressed.
    pub fn generator_live_typed_image<O: Options>(tool: LiveTypedImageProps<O>) -> Self {
        Self::new(rsx! {
            TypedImageShell::<O> { tool, open: open_local as Open }
        })
    }
}

/// The options typed and not yet saved. Dropping the page or the Tool, and
/// closing the dialog, save them, as `main` flushes its write on unmount and
/// `pagehide`: a pause that never ends loses nothing.
struct Unsaved<O> {
    saving: Rc<Saving<O>>,
    options: RefCell<Option<O>>,
    /// A run is waiting for the pause. Saving the options (the page being
    /// left) does not end the wait: the output is still the old one.
    waiting: Cell<bool>,
}

impl<O: Options> Unsaved<O> {
    fn flush(&self) {
        if let Some(options) = self.options.take() {
            self.saving.write(&options);
        }
    }
}

/// The generator, the pause a typed change waits out, and what it has to save.
pub(super) struct Typing<O: 'static, T: 'static> {
    pub(super) generator: Generator<O, T>,
    pause: Signal<Option<Timeout>>,
    unsaved: Signal<Rc<Unsaved<O>>>,
}

impl<O: 'static, T: 'static> Clone for Typing<O, T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<O: 'static, T: 'static> Copy for Typing<O, T> {}

pub(super) fn use_typing<O: Options, T: 'static>(
    generate: fn(&O) -> Result<T, String>,
    key: StorageKey,
    open: Open,
) -> Typing<O, T> {
    let generator = use_generator(generate, key, open);
    let unsaved = use_hook(|| {
        Rc::new(Unsaved {
            saving: generator.saving(),
            options: RefCell::new(None),
            waiting: Cell::new(false),
        })
    });
    // The page being left runs no timer; the listener goes with the Tool.
    use_hook(|| {
        Rc::new(
            on_page_hide({
                let unsaved = unsaved.clone();
                move || unsaved.flush()
            })
            .ok(),
        )
    });
    use_drop({
        let unsaved = unsaved.clone();
        move || unsaved.flush()
    });
    Typing {
        generator,
        pause: use_signal(|| None),
        unsaved: use_signal(|| unsaved),
    }
}

impl<O: Options, T: 'static> Typing<O, T> {
    /// `setOptionsDebounced`: the options change now, and are saved and run
    /// once the user pauses.
    pub(super) fn type_in(&mut self, edit: Edit<O>) {
        if self.hold(edit) {
            self.wait();
        }
    }

    /// Takes the change into the options, and keeps them to be saved. Says
    /// whether they changed.
    pub(super) fn hold(&mut self, edit: Edit<O>) -> bool {
        let held = self.generator.apply(edit);
        if held {
            *self.unsaved.peek().options.borrow_mut() = Some(self.generator.peek_options());
        }
        held
    }

    /// Saves and runs after the pause, and a keystroke before it replaces it.
    fn wait(&mut self) {
        let unsaved = self.unsaved.peek().clone();
        unsaved.waiting.set(true);
        let generator = self.generator;
        let settle = move || {
            unsaved.waiting.set(false);
            unsaved.flush();
            let mut generator = generator;
            generator.generate();
        };
        match Timeout::start(PAUSE, settle.clone()) {
            Ok(timeout) => self.pause.set(Some(timeout)),
            // The host has no timers, so it settles at once.
            Err(_) => settle(),
        }
    }

    /// A run is waiting for the pause, as the timer's start leaves it. The host
    /// has no timers, so a test says so by hand.
    #[cfg(test)]
    pub(super) fn expect_run(&self) {
        self.unsaved.peek().waiting.set(true);
    }

    /// What `pagehide` does: saves what was typed.
    #[cfg(test)]
    pub(super) fn leave_page(&self) {
        self.unsaved.peek().flush();
    }

    /// `setOptionsImmediate`: saved and run at once, with what was typed, and
    /// the pause that waited for more ends.
    pub(super) fn set(&mut self, edit: Edit<O>) {
        let unsaved = self.unsaved.peek().clone();
        let waited = unsaved.options.take().is_some() | unsaved.waiting.replace(false);
        self.pause.set(None);
        if self.generator.apply(edit) || waited {
            self.generator.commit();
        }
    }

    /// The dialog closing: what was typed is saved, nothing waits, and the
    /// output goes.
    pub(super) fn close(&mut self) {
        self.pause.set(None);
        self.unsaved.peek().waiting.set(false);
        self.unsaved.peek().flush();
        self.generator.clear();
    }
}

#[expect(non_snake_case, reason = "a component, named as one")]
pub(super) fn TypedTextShell<O: Options>(props: ShellProps<LiveTypedTextProps<O>>) -> Element {
    let label = props.tool.output.label;
    let placeholder = props.tool.output.placeholder;
    typed(props, |text: &String| {
        text_block(label, label, placeholder, text)
    })
}

#[expect(non_snake_case, reason = "a component, named as one")]
pub(super) fn TypedSwatchesShell<O: Options>(
    props: ShellProps<LiveTypedSwatchesProps<O>>,
) -> Element {
    let output = props.tool.output;
    typed(props, |made: &Swatches| swatches_output(&output, made))
}

#[expect(non_snake_case, reason = "a component, named as one")]
pub(super) fn TypedImageShell<O: Options>(props: ShellProps<LiveTypedImageProps<O>>) -> Element {
    let output = props.tool.output;
    typed(props, |made: &Picture| image_output(&output, made))
}

/// The options and the output in the shell's frame, whatever the Tool makes:
/// `draw` is the output kind's.
fn typed<O: Options, T: Clone + Default + 'static, Out: Clone + PartialEq + 'static>(
    props: ShellProps<LiveProps<O, T, Out, DrawTypedOptions<O>>>,
    draw: impl FnOnce(&T) -> Element,
) -> Element {
    let ShellProps { tool, open } = props;
    let mut typing = use_typing(tool.generate, tool.storage_key, open);
    let set = use_callback(move |edit: Edit<O>| typing.set(edit));
    let type_in = use_callback(move |edit: Edit<O>| typing.type_in(edit));
    let generate = use_callback(move |()| typing.generator.generate());
    let (made, error) = typing.generator.shown();
    let input = (tool.options)(&typing.generator.options(), set, type_in);
    live_frame(
        &tool,
        error,
        generate,
        EventHandler::new(move |()| typing.close()),
        input,
        draw(&made),
    )
}
