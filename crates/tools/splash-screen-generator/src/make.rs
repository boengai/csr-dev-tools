//! The assets: `main`'s `generateAllAssets` and the `process` of
//! `SplashScreenGenerator.tsx`.

use std::rc::Rc;

use logic_splash_screen::{
    Category, Device, IOS_DEVICES, MASKABLE_ICON_SIZES, Orientation, PNG, PWA_ICON_SIZES,
    REDUCING_GAP, Rect, icon_file_name, icon_rect, icon_zip_path, image_scale, manifest_icons,
    meta_tags, splash_rect,
};
use logic_zip::{ZipTime, zip_store};
use platform::image::{Canvas, Format};
use ui::shells::file_processor::{
    Asset, AssetGroup, AssetText, AssetsOutput, Progress, Source, TextBlock,
};
use ui::shells::generator::Making;

use crate::Controls;
use crate::scaled::ScaledDrawer;

/// Why there are no assets, `main`'s words where it has them.
const NO_CONTEXT: &str = "Canvas 2D context unavailable";
const NO_IMAGE: &str = "Image loading failed: Failed to load image";
const NOT_PNG: &str = "Failed to convert canvas to blob";

pub(crate) fn make(
    source: Rc<Source>,
    controls: Controls,
    progress: Progress,
) -> Making<AssetsOutput> {
    Box::pin(async move {
        let report = |done, total| progress.report(done, total);
        generate(&source, &controls, &report).await
    })
}

/// Every asset, in `main`'s order, and the text that names them: each device's
/// portrait and landscape screen, the icons, then the meta tags and the manifest.
pub(crate) async fn generate(
    source: &Source,
    controls: &Controls,
    report: &dyn Fn(usize, usize),
) -> Result<AssetsOutput, String> {
    let image = source.image().ok_or(NO_IMAGE)?;
    let natural = (image.width(), image.height());
    let scale = image_scale(&controls.image_scale);
    // One drawer for every asset, so the source's pixels are read once.
    let mut drawer = ScaledDrawer::new(image, REDUCING_GAP);
    let total = IOS_DEVICES.len() * Orientation::BOTH.len()
        + PWA_ICON_SIZES.len()
        + MASKABLE_ICON_SIZES.len();
    let mut done = 0;
    let mut made = Pngs {
        background: &controls.background,
        drawer: &mut drawer,
    };

    let mut iphone = Vec::new();
    let mut ipad = Vec::new();
    for device in IOS_DEVICES {
        for orientation in Orientation::BOTH {
            let (width, height) = device.size(orientation);
            let rect = splash_rect((width, height), natural, scale);
            let png = made.png((width, height), rect).await?;
            let group = match device.category {
                Category::Iphone => &mut iphone,
                Category::Ipad => &mut ipad,
            };
            group.push(splash_asset(&device, orientation, png));
            done += 1;
            report(done, total);
        }
    }

    let mut icons = Vec::new();
    let standard = PWA_ICON_SIZES.iter().map(|size| (*size, false));
    let maskable = MASKABLE_ICON_SIZES.iter().map(|size| (*size, true));
    for (size, maskable) in standard.chain(maskable) {
        let rect = icon_rect(size, natural, maskable, scale);
        let png = made.png((size, size), rect).await?;
        icons.push(icon_asset(size, maskable, png));
        done += 1;
        report(done, total);
    }

    Ok(AssetsOutput {
        groups: vec![
            AssetGroup {
                label: "iPhone splash",
                assets: iphone,
            },
            AssetGroup {
                label: "iPad splash",
                assets: ipad,
            },
            AssetGroup {
                label: "Android icons",
                assets: icons,
            },
        ],
        texts: vec![
            AssetText::new(TextBlock::new("iOS meta tags", meta_tags(&IOS_DEVICES)))
                .with_zip_path("apple-splash-meta.html".to_owned()),
            AssetText::new(TextBlock::new("Manifest icons JSON", manifest_icons()))
                .with_zip_path("manifest-icons.json".to_owned()),
        ],
    })
}

/// The canvases: the background, the image in its place, and the PNG.
struct Pngs<'a, 'image> {
    background: &'a str,
    drawer: &'a mut ScaledDrawer<'image>,
}

impl Pngs<'_, '_> {
    async fn png(
        &mut self,
        (width, height): (u32, u32),
        at: Option<Rect>,
    ) -> Result<Vec<u8>, String> {
        let canvas = Canvas::new(width, height).map_err(|_| NO_CONTEXT.to_owned())?;
        canvas
            .set_fill_color(self.background)
            .and_then(|()| {
                canvas.fill_rect(platform::image::Rect {
                    x: 0.0,
                    y: 0.0,
                    width: f64::from(width),
                    height: f64::from(height),
                })
            })
            .map_err(|_| NO_CONTEXT.to_owned())?;
        if let Some(at) = at {
            self.drawer.draw(&canvas, rect(at))?;
        }
        let png = canvas
            .encode(Format::Png, None)
            .await
            .map_err(|_| NOT_PNG.to_owned())?;
        if png.bytes.is_empty() {
            return Err(NOT_PNG.to_owned());
        }
        Ok(png.bytes)
    }
}

fn rect(at: Rect) -> logic_resample::Rect {
    logic_resample::Rect {
        x: at.x,
        y: at.y,
        width: at.width,
        height: at.height,
    }
}

/// A splash screen's card: the device, its pixels and the way up.
pub(crate) fn splash_asset(device: &Device, orientation: Orientation, png: Vec<u8>) -> Asset {
    let (width, height) = device.size(orientation);
    Asset::new(
        device.file_name(orientation),
        PNG.to_owned(),
        png,
        device.name.to_owned(),
    )
    .with_details(vec![
        format!("{width}x{height}"),
        orientation.name().to_owned(),
    ])
    .with_zip_path(device.zip_path(orientation))
}

/// An icon's card: its size, and `maskable` for a maskable one.
pub(crate) fn icon_asset(size: u32, maskable: bool, png: Vec<u8>) -> Asset {
    let asset = Asset::new(
        icon_file_name(size, maskable),
        PNG.to_owned(),
        png,
        format!("{size}x{size}"),
    )
    .with_zip_path(icon_zip_path(size, maskable));
    if maskable {
        asset.with_details(vec!["maskable".to_owned()])
    } else {
        asset
    }
}

/// The shell's ZIP: `logic-zip`'s store-mode archive, stamped with the time.
pub(crate) fn zip(entries: &[(&str, &[u8])], now_millis: i64) -> Result<Vec<u8>, String> {
    zip_store(entries, ZipTime::from_unix_millis(now_millis)).map_err(|error| error.to_string())
}
