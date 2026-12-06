//! `main`'s `splash-screen.spec.ts`, case for case, and the arithmetic by hand.

use super::*;

fn find(name: &str) -> Device {
    *IOS_DEVICES.iter().find(|d| d.name == name).unwrap()
}

#[test]
fn there_are_at_least_twenty_devices() {
    assert!(IOS_DEVICES.len() >= 20);
    assert_eq!(IOS_DEVICES.len(), 25);
}

#[test]
fn every_device_has_a_size_and_a_scale() {
    for device in IOS_DEVICES {
        assert!(device.width > 0 && device.height > 0 && device.scale_factor > 0);
    }
}

#[test]
fn the_names_are_unique() {
    let mut names: Vec<_> = IOS_DEVICES.iter().map(|d| d.name).collect();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), IOS_DEVICES.len());
}

#[test]
fn there_are_iphones_and_ipads_and_the_iphones_come_first() {
    let first_ipad = IOS_DEVICES
        .iter()
        .position(|d| d.category == Category::Ipad)
        .unwrap();
    assert_eq!(first_ipad, 20);
    assert!(
        IOS_DEVICES[..first_ipad]
            .iter()
            .all(|d| d.category == Category::Iphone)
    );
    assert!(
        IOS_DEVICES[first_ipad..]
            .iter()
            .all(|d| d.category == Category::Ipad)
    );
}

#[test]
fn the_icon_sizes_are_main_s() {
    assert_eq!(PWA_ICON_SIZES, [48, 72, 96, 128, 144, 192, 384, 512]);
    assert_eq!(MASKABLE_ICON_SIZES, [192, 512]);
}

#[test]
fn the_safe_zone_is_the_middle_eighty_percent() {
    assert!((MASKABLE_SAFE_ZONE_RATIO - 0.8).abs() < f64::EPSILON);
    assert!((512.0 * MASKABLE_SAFE_ZONE_RATIO - 409.6).abs() < 1e-9);
    assert!((192.0 * MASKABLE_SAFE_ZONE_RATIO - 153.6).abs() < 1e-9);
    let padding = (512.0 - 512.0 * MASKABLE_SAFE_ZONE_RATIO) / 2.0;
    assert!((padding - 51.2).abs() < 1e-9);
}

#[test]
fn a_portrait_screen_is_taller_than_wide_and_a_landscape_one_is_the_other_way() {
    for device in IOS_DEVICES {
        let (width, height) = device.size(Orientation::Portrait);
        assert_eq!((width, height), (device.width, device.height));
        assert!(width < height);
        assert_eq!(device.size(Orientation::Landscape), (height, width));
    }
}

#[test]
fn the_tags_are_a_link_for_each_device_in_each_orientation() {
    let tags = meta_tags(&IOS_DEVICES);
    assert_eq!(tags.matches("<link").count(), IOS_DEVICES.len() * 2);
    for words in [
        "rel=\"apple-touch-startup-image\"",
        "device-width:",
        "device-height:",
        "-webkit-device-pixel-ratio:",
        "orientation: portrait",
        "orientation: landscape",
    ] {
        assert!(tags.contains(words), "{words}");
    }
}

#[test]
fn the_tags_say_the_screen_in_points() {
    let tags = meta_tags(&[find("iPhone 17 Pro Max")]);
    assert!(tags.contains("device-width: 440px"));
    assert!(tags.contains("device-height: 956px"));
    assert!(tags.contains("-webkit-device-pixel-ratio: 3)"));
}

#[test]
fn a_link_is_three_lines() {
    let tags = meta_tags(&[find("iPhone 8")]);
    assert_eq!(
        tags,
        "<link rel=\"apple-touch-startup-image\"
  href=\"/ios-splash/iphone-8-portrait.png\"
  media=\"(device-width: 375px) and (device-height: 667px) and (-webkit-device-pixel-ratio: 2) and (orientation: portrait)\">
<link rel=\"apple-touch-startup-image\"
  href=\"/ios-splash/iphone-8-landscape.png\"
  media=\"(device-width: 375px) and (device-height: 667px) and (-webkit-device-pixel-ratio: 2) and (orientation: landscape)\">"
    );
}

#[test]
fn a_half_point_rounds_up_as_math_round_does() {
    let device = Device {
        category: Category::Iphone,
        name: "Odd",
        width: 1125,
        height: 2437,
        scale_factor: 2,
    };
    // 562.5 and 1218.5 points.
    let tags = meta_tags(&[device]);
    assert!(tags.contains("device-width: 563px"));
    assert!(tags.contains("device-height: 1219px"));
}

#[test]
fn a_name_is_a_slug() {
    assert_eq!(slug("iPhone 17 Pro Max"), "iphone-17-pro-max");
    assert_eq!(slug("iPad Pro 12.9\""), "ipad-pro-12-9");
    assert_eq!(slug("iPad mini 8.3\""), "ipad-mini-8-3");
    assert_eq!(slug("--Odd  name!--"), "odd-name");
    assert_eq!(slug("\"\""), "");
    assert_eq!(slug("a\"b"), "ab");
    assert_eq!(slug("a - b"), "a-b");
}

#[test]
fn the_files_are_named_for_the_device_and_the_way_up() {
    let device = find("iPad Pro 12.9\"");
    assert_eq!(
        device.file_name(Orientation::Portrait),
        "ipad-pro-12-9-portrait.png"
    );
    assert_eq!(
        device.zip_path(Orientation::Landscape),
        "ios-splash/ipad-pro-12-9-landscape.png"
    );
    assert_eq!(icon_file_name(192, false), "icon-192x192.png");
    assert_eq!(icon_file_name(512, true), "maskable-icon-512x512.png");
    assert_eq!(icon_zip_path(48, false), "icons/icon-48x48.png");
    assert_eq!(
        icon_zip_path(192, true),
        "icons/maskable/maskable-icon-192x192.png"
    );
}

#[test]
fn every_file_name_is_a_safe_one() {
    for device in IOS_DEVICES {
        for orientation in Orientation::BOTH {
            let name = device.file_name(orientation);
            assert!(
                name.bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b"-.".contains(&b)),
                "{name}"
            );
            assert!(!name.starts_with('-'));
        }
    }
}

#[test]
fn the_manifest_is_the_icons_in_two_space_json() {
    let manifest = manifest_icons();
    assert!(manifest.starts_with(
        "[\n  {\n    \"purpose\": \"any\",\n    \"sizes\": \"48x48\",\n    \"src\": \"/icons/icon-48x48.png\",\n    \"type\": \"image/png\"\n  },\n"
    ));
    assert!(manifest.ends_with(
        "  {\n    \"purpose\": \"maskable\",\n    \"sizes\": \"512x512\",\n    \"src\": \"/icons/maskable/maskable-icon-512x512.png\",\n    \"type\": \"image/png\"\n  }\n]"
    ));
    assert_eq!(manifest.matches("\"any\"").count(), PWA_ICON_SIZES.len());
    assert_eq!(
        manifest.matches("\"maskable\"").count(),
        MASKABLE_ICON_SIZES.len()
    );
}

fn near(rect: Rect, x: f64, y: f64, width: f64, height: f64) {
    for (got, want) in [
        (rect.x, x),
        (rect.y, y),
        (rect.width, width),
        (rect.height, height),
    ] {
        assert!((got - want).abs() < 1e-9, "{rect:?}");
    }
}

#[test]
fn a_square_image_fills_half_the_nearer_edge_and_is_centred() {
    // 1290 x 2796 at 50%: the width is the nearer edge.
    let rect = splash_rect((1290, 2796), (512, 512), 0.5).unwrap();
    near(rect, 322.5, 1075.5, 645.0, 645.0);
}

#[test]
fn a_wide_image_is_fitted_by_its_width_and_a_tall_one_by_its_height() {
    near(
        splash_rect((1000, 1000), (400, 100), 1.0).unwrap(),
        0.0,
        375.0,
        1000.0,
        250.0,
    );
    near(
        splash_rect((1000, 1000), (100, 400), 1.0).unwrap(),
        375.0,
        0.0,
        250.0,
        1000.0,
    );
}

#[test]
fn an_image_is_enlarged_to_fit_as_main_does() {
    near(
        splash_rect((200, 200), (10, 10), 0.5).unwrap(),
        50.0,
        50.0,
        100.0,
        100.0,
    );
}

#[test]
fn a_maskable_icon_keeps_the_image_in_the_safe_zone() {
    near(
        icon_rect(512, (512, 512), true, 1.0).unwrap(),
        51.2,
        51.2,
        409.6,
        409.6,
    );
    near(
        icon_rect(512, (512, 512), false, 1.0).unwrap(),
        0.0,
        0.0,
        512.0,
        512.0,
    );
    near(
        icon_rect(192, (96, 96), true, 0.5).unwrap(),
        57.6,
        57.6,
        76.8,
        76.8,
    );
}

#[test]
fn an_image_with_no_size_has_no_place() {
    assert_eq!(splash_rect((100, 100), (0, 10), 0.5), None);
    assert_eq!(splash_rect((100, 100), (10, 0), 0.5), None);
    assert_eq!(icon_rect(48, (0, 0), false, 0.5), None);
    assert_eq!(icon_rect(48, (0, 10), true, 0.5), None);
    assert_eq!(icon_rect(48, (10, 0), true, 0.5), None);
}

#[test]
fn the_scale_is_the_text_as_a_percent() {
    assert!((image_scale("50") - 0.5).abs() < f64::EPSILON);
    assert!((image_scale(" 100 ") - 1.0).abs() < f64::EPSILON);
    assert!((image_scale("5") - 0.05).abs() < f64::EPSILON);
    assert!(image_scale("").abs() < f64::EPSILON);
    assert!(image_scale("-").is_nan());
    assert!(image_scale("abc").is_nan());
    assert!(image_scale("inf").is_nan());
    assert!(image_scale("NaN").is_nan());
}

#[test]
fn a_light_background_has_a_dark_circle_and_a_dark_one_a_light_circle() {
    assert_eq!(safe_zone_border("#ffffff"), "rgba(0,0,0,0.5)");
    assert_eq!(safe_zone_border("#000000"), "rgba(255,255,255,0.6)");
    // Luminance 0.299 * 255 / 255 is under half; green's 0.587 is over.
    assert_eq!(safe_zone_border("#ff0000"), "rgba(255,255,255,0.6)");
    assert_eq!(safe_zone_border("#00ff00"), "rgba(0,0,0,0.5)");
    assert_eq!(safe_zone_border("#0000ff"), "rgba(255,255,255,0.6)");
}

/// 0.299 * 1 + 0.587 * 173 + 0.114 * 225 is exactly 127.5 of 255: half is not over half.
#[test]
fn a_luminance_of_exactly_half_is_light() {
    assert_eq!(safe_zone_border("#01ade1"), "rgba(255,255,255,0.6)");
}

#[test]
fn a_colour_that_is_not_hex_is_light_on_main() {
    assert_eq!(safe_zone_border("white"), "rgba(255,255,255,0.6)");
    assert_eq!(safe_zone_border("#fff"), "rgba(255,255,255,0.6)");
    assert_eq!(safe_zone_border(""), "rgba(255,255,255,0.6)");
}
