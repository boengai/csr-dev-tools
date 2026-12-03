//! The `image` output: the preview and a button for each Download, the file
//! built only when its button is pressed, and the typed `live` run that draws it.

use std::future::Future;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

use dioxus::core::{AttributeValue, Mutation};

use super::super::image::{
    ImageOutput, LiveTypedImageProps, Picture, PictureDownload, PictureFile, Pressed,
};
use super::super::picture::image_output;
use super::super::typed::TypedImageShell;
use super::*;
use crate::components::code_field::tests::settle;
use crate::frame::presentation::ToolPresentation;

const OUTPUT: ImageOutput = ImageOutput {
    label: "Preview",
    placeholder: "Enter a size",
};

/// Runs a future that is ready the first time it is polled.
fn block_on<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    match future
        .as_mut()
        .poll(&mut Context::from_waker(Waker::noop()))
    {
        Poll::Ready(output) => output,
        Poll::Pending => panic!("the build waited for something"),
    }
}

fn file(bytes: &[u8]) -> PictureFile {
    PictureFile {
        mime_type: "image/png".to_owned(),
        bytes: bytes.to_vec(),
    }
}

/// A Download of the bytes `bytes`, which counts each time it is built.
fn counted(label: &'static str, name: &str, bytes: &'static [u8]) -> PictureDownload {
    PictureDownload::new(label, name, move || {
        RUNS.with(|runs| runs.set(runs.get() + 1));
        std::future::ready(Ok(file(bytes)))
    })
}

fn picture(src: &str) -> Picture {
    Picture {
        alt: "A preview".to_owned(),
        src: src.to_owned(),
        downloads: vec![
            counted("Download PNG", "p.png", b"png"),
            counted("Download SVG", "p.svg", b"svg"),
        ],
    }
}

fn texts(edits: &[Mutation]) -> Vec<String> {
    edits
        .iter()
        .filter_map(|edit| match edit {
            Mutation::CreateTextNode { value, .. } | Mutation::SetText { value, .. } => {
                Some(value.clone())
            }
            _ => None,
        })
        .collect()
}

fn attribute(edits: &[Mutation], name: &str) -> Vec<String> {
    edits
        .iter()
        .filter_map(|edit| match edit {
            Mutation::SetAttribute {
                name: set,
                value: AttributeValue::Text(text),
                ..
            } if *set == name => Some(text.clone()),
            _ => None,
        })
        .collect()
}

fn drawn(made: Picture) -> Vec<Mutation> {
    VirtualDom::new_with_props(|made: Picture| image_output(&OUTPUT, &made), made)
        .rebuild_to_vec()
        .edits
}

/// The preview is the image the Tool gave, named by its alt, the region is
/// marked, and each Download is a button with its own label.
#[test]
fn the_preview_and_a_button_for_each_download_are_drawn() {
    RUNS.with(|runs| runs.set(0));
    let edits = drawn(picture("data:image/svg+xml,%3Csvg%3E"));
    assert_eq!(attribute(&edits, "src"), ["data:image/svg+xml,%3Csvg%3E"]);
    assert_eq!(attribute(&edits, "alt"), ["A preview"]);
    assert_eq!(attribute(&edits, "aria-label"), ["Preview"]);
    assert_eq!(attribute(&edits, "data-has-value"), [String::new()]);
    let shown = texts(&edits);
    assert!(shown.contains(&"Download PNG".to_owned()));
    assert!(shown.contains(&"Download SVG".to_owned()));
    assert!(!shown.contains(&"Enter a size".to_owned()));
    assert_eq!(
        RUNS.with(Cell::get),
        0,
        "a file was built to draw the preview"
    );
}

/// The preview and its alt are attributes, set as text: what a Tool puts in
/// them is never read as markup.
#[test]
fn a_hostile_alt_and_source_are_attribute_text() {
    let hostile = "\"><script>alert(1)</script>";
    let edits = drawn(Picture {
        alt: hostile.to_owned(),
        src: hostile.to_owned(),
        downloads: Vec::new(),
    });
    assert_eq!(attribute(&edits, "alt"), [hostile]);
    assert_eq!(attribute(&edits, "src"), [hostile]);
    assert!(!texts(&edits).iter().any(|text| text.contains("<script>")));
}

/// With no preview there is the placeholder, an unmarked region, no image and
/// no button.
#[test]
fn with_no_preview_there_is_the_placeholder_and_no_button() {
    let edits = drawn(Picture::default());
    assert_eq!(attribute(&edits, "src"), [] as [String; 0]);
    assert_eq!(attribute(&edits, "data-has-value"), [] as [String; 0]);
    let mut shown = texts(&edits);
    shown.sort();
    assert_eq!(shown, ["Enter a size", "Preview"]);
}

/// A press builds the file, hands its bytes, type and name to the browser, and
/// says it was saved.
#[test]
fn a_press_builds_the_file_and_saves_it() {
    RUNS.with(|runs| runs.set(0));
    let download = counted("Download PNG", "p.png", b"png");
    let mut saved = Vec::new();
    let pressed = block_on(download.press(|bytes, mime_type, name| {
        saved.push((bytes.to_vec(), mime_type.to_owned(), name.to_owned()));
        true
    }));
    assert_eq!(pressed, Pressed::Saved("p.png".to_owned()));
    assert_eq!(
        saved,
        [(b"png".to_vec(), "image/png".to_owned(), "p.png".to_owned())]
    );
    assert_eq!(RUNS.with(Cell::get), 1);
}

/// A file that cannot be built is saved as nothing, and a file the browser
/// refuses is a failure too, both named for the file.
#[test]
fn a_file_that_fails_is_not_saved_and_is_named() {
    let broken = PictureDownload::new("Download PNG", "p.png", || {
        std::future::ready(Err("the canvas is too large".to_owned()))
    });
    let pressed = block_on(broken.press(|_, _, _| panic!("nothing was built")));
    assert_eq!(pressed, Pressed::Failed("p.png".to_owned()));
    let refused = counted("Download PNG", "q.png", b"png");
    assert_eq!(
        block_on(refused.press(|_, _, _| false)),
        Pressed::Failed("q.png".to_owned())
    );
}

fn bag(options: &Bag) -> Result<Picture, String> {
    RUNS.with(|runs| runs.set(runs.get() + 1));
    if options.times == 0 {
        return Err("Say it at least once".to_owned());
    }
    Ok(picture("data:image/svg+xml,x"))
}

fn draw_typed(_: &Bag, set: Callback<Edit<Bag>>, type_in: Callback<Edit<Bag>>) -> Element {
    rsx! {
        button { onclick: move |_| set.call(Box::new(|bag: &mut Bag| bag.shout = true)),
            "Set"
        }
        button { onclick: move |_| type_in.call(Box::new(|bag: &mut Bag| bag.times = 3)),
            "Type"
        }
    }
}

fn app() -> Element {
    let register_reset = use_callback(|_: Option<EventHandler<()>>| {});
    use_context_provider(|| ToolPresentation::Page { register_reset });
    let tool: LiveTypedImageProps<Bag> = LiveTypedImageProps {
        title: "Say".to_owned(),
        description: None,
        trigger_label: "Say",
        storage_key: StorageKey::PASSWORD_GENERATOR,
        options: draw_typed,
        generate: bag,
        output: OUTPUT,
    };
    rsx! {
        TypedImageShell::<Bag> { tool, open: open_test as Open }
    }
}

/// Opening runs the Tool once and draws its preview, with no Generate button
/// and no file built.
#[test]
fn the_typed_shell_draws_the_preview_when_it_opens() {
    saved("{}");
    RUNS.with(|runs| runs.set(0));
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    let opened = settle(&mut dom);
    assert_eq!(
        RUNS.with(Cell::get),
        1,
        "one run of the Tool and no file built"
    );
    let shown = texts(&opened);
    assert!(shown.contains(&"Download PNG".to_owned()));
    assert!(!shown.iter().any(|text| text.starts_with("Generate")));
}

/// A Tool that refuses its options draws the reason in the status slot and no
/// preview beside it.
#[test]
fn a_rejection_is_in_the_status_slot_and_there_is_no_preview() {
    saved(r#"{"times":0}"#);
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    let edits = settle(&mut dom);
    assert!(texts(&edits).contains(&"Say it at least once".to_owned()));
    assert_eq!(attribute(&edits, "src"), [] as [String; 0]);
    assert!(!texts(&edits).contains(&"Download PNG".to_owned()));
}
