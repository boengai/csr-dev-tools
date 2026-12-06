//! Splash Screen Generator's numbers and words: `main`'s
//! `src/utils/splash-screen.ts` and `src/constants/splash-screen.ts` without the
//! canvas. The pixels are the browser's own (`platform::image`) and the
//! reductions are `logic-resample`'s; this crate says which files there are,
//! what the HTML and the manifest say about them, and where the image sits in
//! each.

mod devices;
mod geometry;
mod text;

pub use devices::{Category, Device, IOS_DEVICES};
pub use geometry::{Rect, icon_rect, image_scale, safe_zone_border, splash_rect};
pub use text::{icon_file_name, icon_zip_path, manifest_icons, meta_tags, slug};

/// `main`'s `PWA_ICON_SIZES`: the icons that are drawn on the whole square.
pub const PWA_ICON_SIZES: [u32; 8] = [48, 72, 96, 128, 144, 192, 384, 512];

/// `main`'s `MASKABLE_ICON_SIZES`.
pub const MASKABLE_ICON_SIZES: [u32; 2] = [192, 512];

/// How much of a maskable icon is safe from a mask, `main`'s
/// `MASKABLE_SAFE_ZONE_RATIO`.
pub const MASKABLE_SAFE_ZONE_RATIO: f64 = 0.8;

/// Pillow's `thumbnail()` default reducing gap, `main`'s `THUMBNAIL_REDUCING_GAP`.
pub const REDUCING_GAP: f64 = 2.0;

/// The background at first, and after the dialog closes.
pub const INITIAL_BACKGROUND: &str = "#ffffff";

/// The image scale at first, in percent, as the range's text.
pub const INITIAL_SCALE: &str = "50";

/// The type of every file made.
pub const PNG: &str = "image/png";

/// The two ways up a screen can be held.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Orientation {
    Portrait,
    Landscape,
}

impl Orientation {
    /// In the order `main` makes them: portrait, then landscape.
    pub const BOTH: [Self; 2] = [Self::Portrait, Self::Landscape];

    /// What the file name and the media query say.
    pub fn name(self) -> &'static str {
        match self {
            Self::Portrait => "portrait",
            Self::Landscape => "landscape",
        }
    }
}

impl Device {
    /// The screen in `orientation`, `(width, height)` in pixels: a landscape
    /// screen is the portrait one turned.
    pub fn size(&self, orientation: Orientation) -> (u32, u32) {
        match orientation {
            Orientation::Portrait => (self.width, self.height),
            Orientation::Landscape => (self.height, self.width),
        }
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod geometry_tests;
