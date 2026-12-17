//! The differential test: the devices, the file names, the meta tags, the
//! manifest and the place of the image in every asset against what `main`'s
//! Splash Screen Generator (`utils/splash-screen.ts`) answered in Node, over
//! `javascript/corpus.json`. `javascript/corpus.mjs` writes the corpus, with each
//! function as `main` has it. It covers images from 0 to 6,000 pixels on a side,
//! with seeded random sizes, against the sixty assets under fourteen spellings
//! of the Image Scale control, to the last bit.

use logic_splash_screen::{
    Category, IOS_DEVICES, MASKABLE_ICON_SIZES, Orientation, PWA_ICON_SIZES, icon_rect,
    image_scale, manifest_icons, meta_tags, safe_zone_border, slug, splash_rect,
};
use serde::Deserialize;

#[derive(Deserialize)]
struct Device {
    category: String,
    height: u32,
    name: String,
    #[serde(rename = "scaleFactor")]
    scale_factor: u32,
    width: u32,
}

#[derive(Deserialize)]
struct Rects {
    height: u32,
    /// `[x, y, width, height]`, a `null` for what JSON cannot say (NaN), or the
    /// whole rectangle `null` for an image with no size.
    icons: Vec<Option<[Option<f64>; 4]>>,
    scale: String,
    splash: Vec<Option<[Option<f64>; 4]>>,
    width: u32,
}

#[derive(Deserialize)]
struct Border {
    background: String,
    border: String,
}

#[derive(Deserialize)]
struct Scale {
    scale: Option<f64>,
    text: String,
}

#[derive(Deserialize)]
struct Sizes {
    maskable: Vec<u32>,
    pwa: Vec<u32>,
}

#[derive(Deserialize)]
struct Corpus {
    borders: Vec<Border>,
    devices: Vec<Device>,
    manifest: String,
    #[serde(rename = "metaTags")]
    meta_tags: String,
    rects: Vec<Rects>,
    #[serde(rename = "scaleTexts")]
    scale_texts: Vec<Scale>,
    sizes: Sizes,
    slugs: Vec<String>,
}

fn corpus() -> Result<Corpus, serde_json::Error> {
    serde_json::from_str(include_str!("javascript/corpus.json"))
}

/// A number as JSON can say it: `None` is NaN, and a bit pattern otherwise.
fn bits(number: f64) -> Option<u64> {
    (!number.is_nan()).then(|| number.to_bits())
}

fn same(ours: Option<logic_splash_screen::Rect>, theirs: Option<[Option<f64>; 4]>) -> bool {
    match (ours, theirs) {
        (None, None) => true,
        (Some(rect), Some(theirs)) => {
            [rect.x, rect.y, rect.width, rect.height].map(bits) == theirs.map(|n| n.and_then(bits))
        }
        _ => false,
    }
}

#[test]
fn the_devices_are_main_s_in_its_order() {
    let javascript = corpus().unwrap().devices;
    assert_eq!(javascript.len(), IOS_DEVICES.len());
    for (ours, theirs) in IOS_DEVICES.iter().zip(&javascript) {
        assert_eq!(ours.name, theirs.name);
        assert_eq!(
            (ours.width, ours.height, ours.scale_factor),
            (theirs.width, theirs.height, theirs.scale_factor)
        );
        let category = match ours.category {
            Category::Iphone => "iphone",
            Category::Ipad => "ipad",
        };
        assert_eq!(category, theirs.category);
    }
}

#[test]
fn the_icon_sizes_are_main_s() {
    let sizes = corpus().unwrap().sizes;
    assert_eq!(PWA_ICON_SIZES.to_vec(), sizes.pwa);
    assert_eq!(MASKABLE_ICON_SIZES.to_vec(), sizes.maskable);
}

#[test]
fn every_slug_is_main_s() {
    let javascript = corpus().unwrap().slugs;
    let ours: Vec<_> = IOS_DEVICES.iter().map(|d| slug(d.name)).collect();
    assert_eq!(ours, javascript);
}

#[test]
fn the_meta_tags_are_main_s() {
    assert_eq!(meta_tags(&IOS_DEVICES), corpus().unwrap().meta_tags);
}

#[test]
fn the_manifest_is_main_s() {
    assert_eq!(manifest_icons(), corpus().unwrap().manifest);
}

#[test]
fn every_reading_of_the_scale_is_main_s() {
    let corpus = corpus().unwrap();
    assert!(corpus.scale_texts.len() >= 14);
    for case in corpus.scale_texts {
        let ours = image_scale(&case.text);
        assert_eq!(
            bits(ours),
            case.scale.and_then(bits),
            "Number({:?}) / 100",
            case.text
        );
    }
}

#[test]
fn every_place_of_the_image_is_main_s_to_the_last_bit() {
    let corpus = corpus().unwrap();
    assert!(corpus.rects.len() > 150);
    for case in corpus.rects {
        let natural = (case.width, case.height);
        let scale = image_scale(&case.scale);
        let mut splash = Vec::new();
        for device in IOS_DEVICES {
            for orientation in Orientation::BOTH {
                splash.push(splash_rect(device.size(orientation), natural, scale));
            }
        }
        let mut icons = Vec::new();
        for size in PWA_ICON_SIZES {
            icons.push(icon_rect(size, natural, false, scale));
        }
        for size in MASKABLE_ICON_SIZES {
            icons.push(icon_rect(size, natural, true, scale));
        }
        let wording = format!("{}x{} at {:?}", case.width, case.height, case.scale);
        assert_eq!(splash.len(), case.splash.len());
        for (index, (ours, theirs)) in splash.into_iter().zip(case.splash).enumerate() {
            assert!(same(ours, theirs), "splash {index} of {wording}");
        }
        assert_eq!(icons.len(), case.icons.len());
        for (index, (ours, theirs)) in icons.into_iter().zip(case.icons).enumerate() {
            assert!(same(ours, theirs), "icon {index} of {wording}");
        }
    }
}

#[test]
fn every_border_is_main_s() {
    let corpus = corpus().unwrap();
    assert!(corpus.borders.len() >= 10);
    for case in corpus.borders {
        assert_eq!(
            safe_zone_border(&case.background),
            case.border,
            "{:?}",
            case.background
        );
    }
}
