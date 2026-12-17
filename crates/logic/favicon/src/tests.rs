//! `main`'s `favicon.spec.ts`, case for case, and the letterbox by hand.

use super::*;

#[test]
fn there_are_six_sizes() {
    assert_eq!(FAVICON_SIZES.len(), 6);
}

#[test]
fn the_dimensions_are_main_s() {
    let captions = FAVICON_SIZES.map(FaviconSize::caption);
    assert_eq!(
        captions,
        ["16x16", "32x32", "48x48", "180x180", "192x192", "512x512"]
    );
}

#[test]
fn the_180_pixel_one_is_the_apple_touch_icon() {
    let apple = FAVICON_SIZES.iter().find(|size| size.width == 180).unwrap();
    assert_eq!(apple.name, "apple-touch-icon.png");
    assert_eq!(apple.rel, Rel::AppleTouchIcon);
}

#[test]
fn the_others_are_named_for_their_size() {
    for size in FAVICON_SIZES
        .iter()
        .filter(|s| s.rel != Rel::AppleTouchIcon)
    {
        assert_eq!(
            size.name,
            format!("favicon-{}x{}.png", size.width, size.height)
        );
    }
}

#[test]
fn the_tags_are_a_line_for_each_size() {
    assert_eq!(link_tags().split('\n').count(), 6);
}

#[test]
fn the_apple_touch_icon_has_no_type() {
    assert!(
        link_tags().contains(
            r#"<link rel="apple-touch-icon" sizes="180x180" href="/apple-touch-icon.png">"#
        )
    );
}

#[test]
fn the_icons_say_their_type_and_size() {
    let tags = link_tags();
    for size in ["16x16", "32x32", "48x48", "192x192", "512x512"] {
        let line = format!(
            r#"<link rel="icon" type="image/png" sizes="{size}" href="/favicon-{size}.png">"#
        );
        assert!(tags.contains(&line), "{line}");
    }
}

fn square(side: u32) -> FaviconSize {
    FaviconSize {
        width: side,
        height: side,
        name: "x.png",
        rel: Rel::Icon,
    }
}

#[test]
fn a_wide_image_has_bars_above_and_below() {
    let at = letterbox((200, 100), square(32)).unwrap();
    assert_eq!(
        at,
        Letterbox {
            x: 0.0,
            y: 8.0,
            width: 32.0,
            height: 16.0
        }
    );
}

#[test]
fn a_tall_image_has_bars_either_side() {
    let at = letterbox((100, 400), square(32)).unwrap();
    assert_eq!(
        at,
        Letterbox {
            x: 12.0,
            y: 0.0,
            width: 8.0,
            height: 32.0
        }
    );
}

#[test]
fn a_small_image_is_enlarged_to_fit() {
    let at = letterbox((4, 4), square(16)).unwrap();
    assert_eq!(
        at,
        Letterbox {
            x: 0.0,
            y: 0.0,
            width: 16.0,
            height: 16.0
        }
    );
}

#[test]
fn an_image_with_no_size_is_not_drawn() {
    assert_eq!(letterbox((0, 0), square(16)), None);
    assert_eq!(letterbox((0, 7), square(16)), None);
    assert_eq!(letterbox((7, 0), square(16)), None);
}
