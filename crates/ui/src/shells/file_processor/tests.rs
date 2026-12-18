//! The pipeline a File Processor Tool runs, and what the shell draws.

mod drawing;
pub(in crate::shells::file_processor) mod page;
mod picker;
mod pipeline;
mod shell;

use std::cell::Cell;
use std::rc::Rc;

use dioxus::prelude::*;

use self::page::{Page, page};
use super::props::{FileProcessorProps, Source, TextBlock};
use super::run::{Processor, use_processor};

thread_local! {
    /// How often a test's Tool has run: each test runs on its own thread.
    pub(super) static RUNS: Cell<u32> = const { Cell::new(0) };
}

/// A block of the file's name, and one of its size. A file called `bad` is
/// one the Tool cannot make anything of.
fn name_and_size(source: &Source) -> Result<Vec<TextBlock>, String> {
    RUNS.with(|runs| runs.set(runs.get() + 1));
    if source.name() == "bad" {
        return Err("Nothing to make of this".to_owned());
    }
    Ok(vec![
        TextBlock::new("Name", source.name().to_owned()),
        TextBlock::new("Size", source.size().to_string()).with_details("bytes".to_owned()),
    ])
}

fn draw(source: &Source) -> Element {
    rsx! {
        p { "Source: {source.name()}" }
    }
}

pub(super) fn tool() -> FileProcessorProps {
    FileProcessorProps {
        title: "Name it".to_owned(),
        description: None,
        trigger_label: "Name",
        upload_label: "Select image",
        noun: "image",
        accept: "image/png",
        reject_label: "Not a PNG",
        placeholder: "Add an image to name it",
        source: draw,
        process: name_and_size,
    }
}

/// A PNG of this name, 100 bytes.
pub(super) fn png(name: &str) -> Source {
    Source::new(
        name.to_owned(),
        100,
        "image/png".to_owned(),
        Rc::from(&b"x"[..]),
        (8, 4),
        None,
    )
}

/// Where the test component leaves its `Processor`.
#[derive(Clone, Default)]
struct Kept(Rc<Cell<Option<Processor>>>);

/// A `Processor` in a mounted component.
pub(super) fn mount() -> (VirtualDom, Processor) {
    let kept = Kept::default();
    let mut vdom = VirtualDom::new(|| {
        let processor = use_processor(&tool());
        use_context::<Kept>().0.set(Some(processor));
        rsx! {}
    })
    .with_root_context(kept.clone());
    vdom.rebuild_in_place();
    let processor = kept.0.get().unwrap();
    (vdom, processor)
}
