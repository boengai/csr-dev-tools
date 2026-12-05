//! What `main`'s `ImageCropper.tsx` draws and does, and the Tool's props.

use std::pin::pin;
use std::rc::Rc;
use std::task::{Context, Poll, Waker};

use dioxus::core::{AttributeValue, Mutation};
use dioxus::prelude::*;
use logic_image_crop::{Aspect, Rect, Region, View};
use ui::shells::file_processor::{FileOutput, ResultView, Source};

use super::*;

fn source(name: &str, dims: (u32, u32)) -> Source {
    Source::new(
        name.to_owned(),
        100,
        "image/png".to_owned(),
        Rc::from(&b"x"[..]),
        dims,
        None,
    )
}

fn texts(edits: Vec<Mutation>) -> Vec<String> {
    let mut written = Vec::new();
    for edit in edits {
        if let Mutation::CreateTextNode { value, .. } = edit {
            written.push(value);
        }
    }
    written
}

fn controls_drawn(state: CropState) -> (Vec<String>, Vec<String>) {
    let mut dom = VirtualDom::new_with_props(
        |state: CropState| draw_controls(&state, Callback::new(|_| {})),
        state,
    );
    let edits = dom.rebuild_to_vec().edits;
    let pressed = edits
        .iter()
        .filter_map(|edit| match edit {
            Mutation::SetAttribute {
                name: "aria-pressed",
                value: AttributeValue::Text(value),
                ..
            } => Some(value.clone()),
            _ => None,
        })
        .collect();
    (texts(edits), pressed)
}

#[test]
fn the_presets_are_five_buttons_in_main_s_order() {
    let (shown, _) = controls_drawn(CropState::default());
    assert_eq!(shown, ["Free", "16:9", "4:3", "1:1", "3:2"]);
}

#[test]
fn the_chosen_preset_is_the_pressed_one() {
    let state = CropState {
        aspect: Aspect::Square,
        ..CropState::default()
    };
    let (_, pressed) = controls_drawn(state);
    assert_eq!(pressed, ["false", "false", "false", "true", "false"]);
}

#[test]
fn the_size_of_the_crop_shows_once_there_is_one() {
    let (shown, _) = controls_drawn(CropState::default());
    assert!(
        !shown.iter().any(|text| text.starts_with("Size")),
        "{shown:?}"
    );
    let mut state = CropState::default();
    state.loaded(View {
        display: (500, 400),
        natural: (1000, 800),
    });
    let (shown, _) = controls_drawn(state);
    assert!(
        shown.contains(&"Size: 800 x 640 px".to_owned()),
        "{shown:?}"
    );
}

/// The attributes the result pane sets: static text lives in the template, so
/// what a render shows is read from what varies.
fn result_attributes(url: Option<&'static str>, pending: bool) -> Vec<(String, String)> {
    let mut dom = VirtualDom::new_with_props(
        move |source: Rc<Source>| {
            let file = url.map(|_| FileOutput {
                mime_type: "image/png".to_owned(),
                bytes: vec![1],
            });
            draw_result(&ResultView {
                source: &source,
                pending,
                result: file.as_ref(),
                url,
            })
        },
        Rc::new(source("a.png", (8, 8))),
    );
    dom.rebuild_to_vec()
        .edits
        .into_iter()
        .filter_map(|edit| match edit {
            Mutation::SetAttribute {
                name,
                value: AttributeValue::Text(value),
                ..
            } => Some((name.to_owned(), value)),
            _ => None,
        })
        .collect()
}

#[test]
fn with_no_result_there_is_no_image() {
    let shown = result_attributes(None, false);
    assert!(shown.iter().all(|(name, _)| name != "src"), "{shown:?}");
}

#[test]
fn a_result_is_shown_from_its_url() {
    let shown = result_attributes(Some("blob:x"), false);
    assert!(
        shown.contains(&("src".to_owned(), "blob:x".to_owned())),
        "{shown:?}"
    );
    assert!(
        !shown.iter().any(|(_, value)| value.contains("opacity-50")),
        "{shown:?}"
    );
}

/// What is on show stays while the next run is awaited, dimmed.
#[test]
fn a_result_is_dimmed_while_the_next_is_awaited() {
    let shown = result_attributes(Some("blob:x"), true);
    assert!(
        shown.iter().any(|(_, value)| value.contains("opacity-50")),
        "{shown:?}"
    );
}

#[test]
fn the_download_is_cropped_and_the_sources_name() {
    let output = FileOutput {
        mime_type: "image/png".to_owned(),
        bytes: Vec::new(),
    };
    let state = CropState::default();
    assert_eq!(
        name(&output, &source("holiday.jpeg", (1, 1)), &state),
        "cropped-holiday.jpeg"
    );
    assert_eq!(
        name(&output, &source("scan", (1, 1)), &state),
        "cropped-scan.scan"
    );
}

fn cut_now(source: Source, state: CropState) -> Result<FileOutput, String> {
    let mut run = pin!(cut(Rc::new(source), state));
    let Poll::Ready(made) = run.as_mut().poll(&mut Context::from_waker(Waker::noop())) else {
        unreachable!("nothing waits for the browser")
    };
    made
}

/// A file the browser could not decode has no image: the run says so.
#[test]
fn a_file_with_no_decoded_image_fails_to_crop() {
    assert_eq!(
        cut_now(source("a.png", (0, 0)), CropState::default()),
        Err("Image loading failed: Failed to load image".to_owned())
    );
}

#[test]
fn the_crop_is_kept_in_the_file_s_pixels() {
    let mut state = CropState::default();
    state.loaded(View {
        display: (100, 100),
        natural: (400, 400),
    });
    state.committed(Rect {
        x: 10.0,
        y: 10.0,
        width: 20.0,
        height: 20.0,
    });
    assert_eq!(
        state.region,
        Some(Region {
            x: 40,
            y: 40,
            width: 80,
            height: 80
        })
    );
}

#[test]
fn only_a_jpeg_and_a_webp_keep_their_type() {
    assert_eq!(cut::format("image/jpeg"), platform::image::Format::Jpeg);
    assert_eq!(cut::format("image/webp"), platform::image::Format::Webp);
    assert_eq!(cut::format("image/png"), platform::image::Format::Png);
    assert_eq!(cut::format("image/gif"), platform::image::Format::Png);
    assert_eq!(cut::format(""), platform::image::Format::Png);
}
