//! What `main`'s `SplashScreenGenerator.tsx` draws and does, and the Tool's props.

use std::pin::pin;
use std::rc::Rc;
use std::task::{Context, Poll, Waker};

use dioxus::core::{AttributeValue, Mutation};
use dioxus::prelude::*;
use logic_splash_screen::Orientation;
use ui::shells::file_processor::Source;

use super::*;
use crate::controls::draw_controls;
use crate::make::{generate, icon_asset, splash_asset};
use crate::pane::{TOO_SMALL, preview};

fn controls(background: &str, image_scale: &str) -> Controls {
    Controls {
        background: background.to_owned(),
        image_scale: image_scale.to_owned(),
    }
}

fn initial() -> Controls {
    controls("#ffffff", "50")
}

/// What the app writes when it first renders `app` with `props`: its text, and
/// each attribute it sets, as `name=value`.
fn rendered<P: Clone + 'static>(app: fn(P) -> Element, props: P) -> (Vec<String>, Vec<String>) {
    let mut dom = VirtualDom::new_with_props(app, props);
    let (mut texts, mut attributes) = (Vec::new(), Vec::new());
    for edit in dom.rebuild_to_vec().edits {
        match edit {
            Mutation::CreateTextNode { value, .. } => texts.push(value),
            Mutation::SetAttribute {
                name,
                value: AttributeValue::Text(value),
                ..
            } => attributes.push(format!("{name}={value}")),
            _ => {}
        }
    }
    (texts, attributes)
}

fn preview_of(controls: &Controls, natural: (u32, u32)) -> (Vec<String>, Vec<String>) {
    let props = (controls.clone(), natural);
    rendered(
        |(controls, natural): (Controls, (u32, u32))| {
            preview(&controls, Some("blob:logo"), natural)
        },
        props,
    )
}

#[test]
fn the_controls_row_says_the_colour_and_the_scale() {
    let (shown, attributes) = rendered(
        |controls: Controls| draw_controls(&controls, Callback::new(|_| {})),
        initial(),
    );
    assert_eq!(shown, ["Image Scale (50%)", "#ffffff"]);
    assert!(
        attributes.contains(&"value=#ffffff".to_owned()),
        "{attributes:?}"
    );
    assert!(
        attributes.contains(&"value=50".to_owned()),
        "{attributes:?}"
    );
}

#[test]
fn the_controls_row_says_the_controls_it_is_given() {
    let (shown, attributes) = rendered(
        |controls: Controls| draw_controls(&controls, Callback::new(|_| {})),
        controls("#102030", "75"),
    );
    assert_eq!(shown, ["Image Scale (75%)", "#102030"]);
    assert!(
        attributes.contains(&"value=#102030".to_owned()),
        "{attributes:?}"
    );
    assert!(
        attributes.contains(&"value=75".to_owned()),
        "{attributes:?}"
    );
}

#[test]
fn an_empty_scale_box_shows_as_empty() {
    let (shown, _) = rendered(
        |controls: Controls| draw_controls(&controls, Callback::new(|_| {})),
        controls("#ffffff", ""),
    );
    assert_eq!(shown[0], "Image Scale (%)");
}

#[test]
fn the_scale_runs_from_ten_to_a_hundred_in_fives() {
    let (_, attributes) = rendered(
        |controls: Controls| draw_controls(&controls, Callback::new(|_| {})),
        initial(),
    );
    for wanted in ["min=10", "max=100", "step=5"] {
        assert!(
            attributes.contains(&wanted.to_owned()),
            "{wanted}: {attributes:?}"
        );
    }
}

#[test]
fn the_preview_shows_the_image_three_times() {
    let (shown, attributes) = preview_of(&initial(), (1024, 1024));
    assert!(shown.is_empty(), "{shown:?}");
    let sources = attributes.iter().filter(|a| *a == "src=blob:logo");
    assert_eq!(sources.count(), 3);
}

#[test]
fn the_preview_shows_the_chosen_scale_and_background() {
    let (_, attributes) = preview_of(&controls("#336699", "65"), (1024, 1024));
    let style = |text: &str| attributes.iter().any(|a| a == &format!("style={text}"));
    assert!(style("height: 65%; width: 65%"), "{attributes:?}");
    assert!(style("background-color: #336699"), "{attributes:?}");
    assert!(
        style("background-color: #336699; height: 128px; width: 59px"),
        "{attributes:?}"
    );
    assert!(
        style("background-color: #336699; height: 59px; width: 128px"),
        "{attributes:?}"
    );
}

#[test]
fn the_safe_zone_is_dashed_dark_on_a_light_background_and_light_on_a_dark_one() {
    let (_, light) = preview_of(&controls("#ffffff", "50"), (1024, 1024));
    assert!(
        light.contains(&"style=border-color: rgba(0,0,0,0.5); height: 80%; width: 80%".to_owned())
    );
    let (_, dark) = preview_of(&controls("#000000", "50"), (1024, 1024));
    assert!(dark.contains(
        &"style=border-color: rgba(255,255,255,0.6); height: 80%; width: 80%".to_owned()
    ));
}

#[test]
fn a_source_under_512_pixels_on_either_side_is_warned_of() {
    let warning = TOO_SMALL;
    for natural in [(511, 1024), (1024, 511), (0, 0)] {
        let (shown, _) = preview_of(&initial(), natural);
        assert!(shown.contains(&warning.to_owned()), "{natural:?}");
    }
    for natural in [(512, 512), (4000, 700)] {
        let (shown, _) = preview_of(&initial(), natural);
        assert!(!shown.contains(&warning.to_owned()), "{natural:?}");
    }
}

#[test]
fn an_image_the_browser_gave_no_url_is_not_shown() {
    let (_, attributes) = rendered(|(): ()| preview(&initial(), None, (600, 600)), ());
    assert!(
        !attributes.iter().any(|a| a.starts_with("src=")),
        "{attributes:?}"
    );
}

fn source(dims: (u32, u32)) -> Source {
    Source::new(
        "logo.png".to_owned(),
        10,
        "image/png".to_owned(),
        Rc::from(&b"x"[..]),
        dims,
        None,
    )
}

/// A file the browser did not decode has no image: the run says so, and the
/// status slot shows `main`'s label.
#[test]
fn a_file_with_no_decoded_image_makes_no_assets() {
    let one = source((0, 0));
    let controls = initial();
    let mut run = pin!(generate(&one, &controls, &|_, _| {}));
    let made = run.as_mut().poll(&mut Context::from_waker(Waker::noop()));
    let Poll::Ready(made) = made else {
        unreachable!("nothing waits for the browser")
    };
    assert_eq!(
        made,
        Err("Image loading failed: Failed to load image".to_owned())
    );
}

#[test]
fn a_splash_card_names_the_device_its_pixels_and_the_way_up() {
    let device = *logic_splash_screen::IOS_DEVICES
        .iter()
        .find(|d| d.name == "iPad Pro 12.9\"")
        .unwrap();
    let asset = splash_asset(&device, Orientation::Landscape, vec![1, 2]);
    assert_eq!(asset.name, "ipad-pro-12-9-landscape.png");
    assert_eq!(asset.caption, "iPad Pro 12.9\"");
    assert_eq!(asset.details, ["2732x2048", "landscape"]);
    assert_eq!(
        asset.zip_path.as_deref(),
        Some("ios-splash/ipad-pro-12-9-landscape.png")
    );
    assert_eq!(
        (asset.mime_type.as_str(), asset.bytes),
        ("image/png", vec![1, 2])
    );
}

#[test]
fn an_icon_card_says_its_size_and_a_maskable_one_says_so() {
    let plain = icon_asset(192, false, vec![]);
    assert_eq!(plain.name, "icon-192x192.png");
    assert_eq!(plain.caption, "192x192");
    assert_eq!(plain.details, Vec::<String>::new());
    assert_eq!(plain.zip_path.as_deref(), Some("icons/icon-192x192.png"));
    let maskable = icon_asset(512, true, vec![]);
    assert_eq!(maskable.name, "maskable-icon-512x512.png");
    assert_eq!(maskable.details, ["maskable"]);
    assert_eq!(
        maskable.zip_path.as_deref(),
        Some("icons/maskable/maskable-icon-512x512.png")
    );
}

/// The shell hands over every path as `main` names it, folders and all.
#[test]
fn the_zip_holds_each_file_at_its_path_with_its_bytes() {
    let entries: [(&str, &[u8]); 3] = [
        ("ios-splash/iphone-8-portrait.png", b"splash"),
        ("icons/maskable/maskable-icon-192x192.png", b"icon"),
        ("manifest-icons.json", b"[]"),
    ];
    let zipped = zip(&entries, 1_764_000_000_000).unwrap();
    assert_eq!(&zipped[..4], b"PK\x03\x04");
    for (path, bytes) in entries {
        let named = zipped
            .windows(path.len())
            .any(|name| name == path.as_bytes());
        let held = zipped.windows(bytes.len()).any(|body| body == bytes);
        assert!(named && held, "{path}");
    }
}
