//! What `main`'s `PlaceholderImageGenerator.tsx`, its dom spec and its journeys
//! do with the options. The image is `logic-placeholder-image`'s, held to
//! `main`'s there; what is held here is what the Tool saves, draws and shows.

use std::future::Future;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

mod drawn;

use self::drawn::drawn;
use super::options::{preset_of, preset_value};
use super::*;

fn options(width: &str, height: &str) -> Options {
    Options {
        width: width.to_owned(),
        height: height.to_owned(),
        ..Options::default()
    }
}

/// `initial`, saved in the order `main` saves it.
#[test]
fn it_starts_on_800_by_600_grey_with_no_text() {
    assert_eq!(
        serde_json::to_string(&Options::default()).unwrap(),
        r##"{"bgColor":"#cccccc","bgHexInput":"#cccccc","height":"600","text":"","textColor":"#666666","textHexInput":"#666666","width":"800"}"##
    );
}

/// The persistence golden, as `main` wrote it.
#[test]
fn what_main_saved_is_read_back_and_written_the_same() {
    let saved = r##"{"bgColor":"#cccccc","bgHexInput":"#cccccc","height":"600","text":"Hello","textColor":"#666666","textHexInput":"#666666","width":"640"}"##;
    let options: Options = serde_json::from_str(saved).unwrap();
    assert_eq!(
        (options.text.as_str(), options.width.as_str()),
        ("Hello", "640")
    );
    assert_eq!(serde_json::to_string(&options).unwrap(), saved);
}

/// A width that is not a number is still text, so it is kept: the Tool says it
/// is not a size in the status slot (the layout fixture's `wide`).
#[test]
fn a_saved_width_that_is_not_a_number_is_kept_and_refused_on_generating() {
    let kept = options("abc", "600");
    assert_eq!(
        picture(&kept).err().as_deref(),
        Some("Enter valid dimensions (e.g., 800 x 600)")
    );
}

/// Dom spec: previews the image live, with PNG and SVG downloads under it.
#[test]
fn it_previews_the_image_with_a_png_and_an_svg_download() {
    let made = picture(&Options::default()).unwrap();
    assert_eq!(
        made.alt,
        "Placeholder preview: 800x600, background #cccccc, text #666666"
    );
    assert!(made.src.starts_with("data:image/svg+xml,%3Csvg"));
    let downloads: Vec<_> = made
        .downloads
        .iter()
        .map(|download| (download.label, download.filename.as_str()))
        .collect();
    assert_eq!(
        downloads,
        [
            ("Download PNG", "placeholder-800x600.png"),
            ("Download SVG", "placeholder-800x600.svg"),
        ]
    );
    let changed = picture(&options("400", "600")).unwrap();
    assert!(changed.alt.contains("400x600"));
}

/// Dom spec: bad dimensions are in the status slot, with no preview.
#[test]
fn bad_dimensions_are_an_input_error_and_there_is_no_preview() {
    let too_big = picture(&options("5000", "600")).err();
    assert_eq!(too_big.as_deref(), Some("Maximum dimension is 4096x4096"));
    let blank = picture(&options("", "600")).err().unwrap();
    assert!(blank.contains("valid dimensions"), "{blank}");
}

/// The journey: a custom text, a colour, and a size, each in the alt.
#[test]
fn the_text_and_the_colours_are_in_the_alt() {
    let mut set = Options {
        text: "Hello World".to_owned(),
        ..Options::default()
    };
    set.pick_background("#ff0000".to_owned());
    let alt = picture(&set).unwrap().alt;
    assert_eq!(
        alt,
        "Placeholder preview: Hello World, background #ff0000, text #666666"
    );
}

/// Dom spec: keeps a half-typed hex out of the image until it parses.
#[test]
fn a_half_typed_hex_stays_in_its_box_and_out_of_the_image_until_it_parses() {
    let mut set = Options::default();
    set.type_background("#ff".to_owned());
    assert_eq!(set.bg_hex_input, "#ff");
    assert_eq!(set.bg_color, "#cccccc");
    assert!(picture(&set).unwrap().alt.contains("background #cccccc"));
    set.type_background("#f00".to_owned());
    assert_eq!(set.bg_hex_input, "#f00");
    assert_eq!(set.bg_color, "#ff0000", "the picker is given six digits");
    assert!(picture(&set).unwrap().alt.contains("background #ff0000"));
}

#[test]
fn the_text_colour_follows_the_same_rule() {
    let mut set = Options::default();
    set.type_text_color("#12".to_owned());
    assert_eq!(
        (set.text_hex_input.as_str(), set.text_color.as_str()),
        ("#12", "#666666")
    );
    set.type_text_color("#ABC".to_owned());
    assert_eq!(
        (set.text_hex_input.as_str(), set.text_color.as_str()),
        ("#ABC", "#AABBCC")
    );
    set.pick_text_color("#123456".to_owned());
    assert_eq!(
        (set.text_hex_input.as_str(), set.text_color.as_str()),
        ("#123456", "#123456")
    );
}

#[test]
fn a_picked_background_sets_the_box_too() {
    let mut set = Options::default();
    set.type_background("#zz".to_owned());
    set.pick_background("#00ff00".to_owned());
    assert_eq!(
        (set.bg_hex_input.as_str(), set.bg_color.as_str()),
        ("#00ff00", "#00ff00")
    );
}

/// The journey: a preset fills both sides.
#[test]
fn a_preset_sets_both_sides() {
    let banner = preset_of("1200x630").unwrap();
    let mut set = Options::default();
    set.set_preset(banner);
    assert_eq!((set.width.as_str(), set.height.as_str()), ("1200", "630"));
    assert_eq!(preset_of("1x1"), None);
    assert_eq!(preset_of(""), None);
    for preset in logic_placeholder_image::PRESETS {
        assert_eq!(preset_of(&preset_value(preset)), Some(preset));
    }
}

/// An SVG download is the SVG of the preview, built from the options.
#[test]
fn the_svg_download_is_the_svg_text() {
    let made = picture(&options("10", "10")).unwrap();
    let svg = &made.downloads[1];
    let file = block_on(svg.file()).unwrap();
    assert_eq!(file.mime_type, "image/svg+xml");
    let text = String::from_utf8(file.bytes).unwrap();
    assert!(text.starts_with("<svg xmlns="));
    assert!(text.contains(">10x10</text>"));
}

/// The host has no canvas, so a PNG cannot be drawn there: the reason is the
/// browser's, and the Download toasts that it failed.
#[test]
fn a_png_the_browser_cannot_draw_is_a_reason_and_not_a_panic() {
    let image = placeholder(Fields {
        width: "10",
        height: "10",
        bg_color: "#cccccc",
        text: "",
        text_color: "#666666",
    })
    .unwrap();
    assert!(block_on(png::draw(&image)).is_err());
}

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

/// The controls the journeys and the names spec find by name, showing the
/// options.
#[test]
fn the_boxes_and_pickers_are_named_and_show_the_options() {
    let drawn = drawn(Options::default());
    for name in [
        "placeholder-width",
        "placeholder-height",
        "placeholder-bg-hex",
        "placeholder-text-color-hex",
        "placeholder-text",
    ] {
        assert!(drawn.has("name", name), "{name}");
    }
    for label in [
        "Background Color",
        "Text Color",
        "Background hex value",
        "Text color hex value",
        "Preset size",
    ] {
        assert!(drawn.has("aria-label", label), "{label}");
    }
    // Each caption is the label of its picker, so pressing it opens the picker.
    for id in ["placeholder-bg-color", "placeholder-text-color"] {
        assert!(drawn.has("id", id), "{id}");
        assert!(drawn.has("for", id), "{id}");
    }
    assert!(drawn.has("value", "800") && drawn.has("value", "600"));
    assert!(drawn.has("value", "#cccccc") && drawn.has("value", "#666666"));
    assert!(drawn.has("placeholder", "800x600"));
    for text in [
        "Width",
        "Height",
        "Custom Text",
        "Background Color",
        "Text Color",
        "Preset sizes",
    ] {
        assert!(drawn.texts.contains(&text.to_owned()), "{text}");
    }
}

/// The picker takes six digits whatever the box holds, and the custom text's
/// hint follows the size, falling back to the default for an empty side.
#[test]
fn the_picker_is_written_out_and_the_hint_follows_the_size() {
    let mut set = options("", "320");
    set.bg_color = "#abc".to_owned();
    let drawn = drawn(set);
    assert!(drawn.has("value", "#aabbcc"));
    assert!(drawn.has("placeholder", "800x320"));
    let drawn = self::drawn(options("1200", ""));
    assert!(drawn.has("placeholder", "1200x600"));
}
