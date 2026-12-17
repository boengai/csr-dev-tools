//! The pipeline a Generator Tool runs, and what the shell draws.

mod drawing;
mod fields;
mod files;
mod image;
mod live;
mod pipeline;
mod shell;
mod swatches;
mod typed;
mod waits;

use std::cell::Cell;
use std::rc::Rc;

use dioxus::prelude::*;
use persist::{MemoryStore, Store};
use registry::StorageKey;
use serde::{Deserialize, Serialize};

use super::props::{Edit, GeneratorProps, ListOutput};
use super::run::{Generator, use_generator};
use super::saved::Open;

const KEY: &str = "csr-dev-tools-password-generator";

thread_local! {
    /// The store a test's Tool saves in: each test runs on its own thread.
    pub(super) static STORE: Rc<MemoryStore> = Rc::default();
    /// How often a test's Tool has generated.
    pub(super) static RUNS: Cell<u32> = const { Cell::new(0) };
}

/// A Tool's options: a number and a switch, in the order a Tool declares them.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(super) struct Bag {
    pub(super) shout: bool,
    pub(super) times: u32,
}

impl Default for Bag {
    fn default() -> Self {
        Self {
            shout: false,
            times: 2,
        }
    }
}

/// The store a test's Tool saves in.
fn open_test() -> Rc<dyn Store> {
    STORE.with(Rc::clone)
}

/// `hi`, `times` times, and in capitals when it shouts. None at all is an
/// error, as a Tool's bad option is.
fn say(bag: &Bag) -> Result<Vec<String>, String> {
    RUNS.with(|runs| runs.set(runs.get() + 1));
    if bag.times == 0 {
        return Err("Say it at least once".to_owned());
    }
    let word = if bag.shout { "HI" } else { "hi" };
    Ok((0..bag.times).map(|_| word.to_owned()).collect())
}

fn draw(_: &Bag, set: Callback<Edit<Bag>>) -> Element {
    let toggle = move |_| {
        set.call(Box::new(|bag: &mut Bag| bag.shout = !bag.shout));
    };
    rsx! {
        button { onclick: toggle, "Shout" }
    }
}

/// An edit that replaces the options with `bag`.
fn replace(bag: Bag) -> Edit<Bag> {
    Box::new(move |options| *options = bag)
}

fn tool() -> GeneratorProps<Bag> {
    GeneratorProps {
        title: "Say".to_owned(),
        description: None,
        trigger_label: "Say",
        storage_key: StorageKey::PASSWORD_GENERATOR,
        options: draw,
        generate: say,
        generate_label: "Say again",
        output: ListOutput {
            label: "Words",
            item_label: "word",
            placeholder: "Press Say again",
        },
    }
}

/// A Tool of `list` rows.
type Rows = Generator<Bag, Vec<String>>;

/// Where the test component leaves its `Generator`.
#[derive(Clone, Default)]
struct Kept(Rc<Cell<Option<Rows>>>);

/// A `Generator` in a mounted component, saving in the test store.
fn mount() -> (VirtualDom, Rows) {
    mount_in(open_test)
}

/// [`mount`] for a Tool that saves where `open` says.
fn mount_in(open: Open) -> (VirtualDom, Rows) {
    let kept = Kept::default();
    let mut vdom = VirtualDom::new(|| {
        let tool = tool();
        let generator = use_generator(tool.generate, tool.storage_key, use_context::<Open>());
        use_context::<Kept>().0.set(Some(generator));
        rsx! {}
    })
    .with_root_context(kept.clone())
    .with_root_context(open);
    vdom.rebuild_in_place();
    let generator = kept.0.get().unwrap();
    (vdom, generator)
}

/// Saves `text` under the Tool's key, as a Tool that was closed left it.
fn saved(text: &str) -> Rc<MemoryStore> {
    let store = STORE.with(Rc::clone);
    store.set(KEY, text).unwrap();
    store
}

fn words(items: &[&str]) -> Rc<Vec<String>> {
    Rc::new(items.iter().map(|item| (*item).to_owned()).collect())
}
