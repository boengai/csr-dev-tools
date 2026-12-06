//! Favicon Generator's numbers and words: `main`'s `src/utils/favicon.ts` without
//! the canvas. The pixels are the browser's own (`platform::image`) and the
//! reductions are `logic-resample`'s; this crate says which files there are, what
//! the HTML says about them, and where the image sits in each.
//!
//! `main` builds the six PNGs below and the link tags, and nothing else: it has
//! no `.ico`, no apple-touch variants beyond the 180 px one, and no
//! `site.webmanifest`, so neither has this port.

/// How a file is named in the HTML, `main`'s `rel`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rel {
    Icon,
    AppleTouchIcon,
}

/// One favicon, `main`'s `FaviconSize`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FaviconSize {
    pub width: u32,
    pub height: u32,
    pub name: &'static str,
    pub rel: Rel,
}

impl FaviconSize {
    /// What its card says under its thumbnail: `32x32`.
    pub fn caption(self) -> String {
        format!("{}x{}", self.width, self.height)
    }
}

/// The sizes, in the order `main` lists them: its cards, its ZIP and its tags.
pub const FAVICON_SIZES: [FaviconSize; 6] = [
    FaviconSize {
        width: 16,
        height: 16,
        name: "favicon-16x16.png",
        rel: Rel::Icon,
    },
    FaviconSize {
        width: 32,
        height: 32,
        name: "favicon-32x32.png",
        rel: Rel::Icon,
    },
    FaviconSize {
        width: 48,
        height: 48,
        name: "favicon-48x48.png",
        rel: Rel::Icon,
    },
    FaviconSize {
        width: 180,
        height: 180,
        name: "apple-touch-icon.png",
        rel: Rel::AppleTouchIcon,
    },
    FaviconSize {
        width: 192,
        height: 192,
        name: "favicon-192x192.png",
        rel: Rel::Icon,
    },
    FaviconSize {
        width: 512,
        height: 512,
        name: "favicon-512x512.png",
        rel: Rel::Icon,
    },
];

/// Pillow's `thumbnail()` default reducing gap, `main`'s `THUMBNAIL_REDUCING_GAP`:
/// a little less exact than the Image Resizer's gap of 3, and faster wherever a
/// size is reduced 4x or more.
pub const REDUCING_GAP: f64 = 2.0;

/// The type of every file made.
pub const PNG: &str = "image/png";

/// `main`'s `generateFaviconLinkTags`: one `<link>` per size, a line each, the
/// same for every source.
pub fn link_tags() -> String {
    FAVICON_SIZES
        .iter()
        .map(|size| match size.rel {
            Rel::AppleTouchIcon => format!(
                r#"<link rel="apple-touch-icon" sizes="{}x{}" href="/{}">"#,
                size.width, size.height, size.name
            ),
            Rel::Icon => format!(
                r#"<link rel="icon" type="image/png" sizes="{}x{}" href="/{}">"#,
                size.width, size.height, size.name
            ),
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Where the image is drawn in a favicon: a rectangle in canvas pixels, with
/// fractions kept.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Letterbox {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

/// `main`'s `resizeToCanvas`: an image of `natural` pixels, scaled to fit the
/// favicon whole and centred, so a wide image has bars above and below. The
/// same `f64` arithmetic, in the same order. An image with no size of its own
/// (an SVG with no `width` and `height`) has no rectangle, and `main` draws
/// nothing for it: the favicon is blank.
pub fn letterbox(natural: (u32, u32), size: FaviconSize) -> Option<Letterbox> {
    let (image_width, image_height) = (f64::from(natural.0), f64::from(natural.1));
    if image_width == 0.0 || image_height == 0.0 {
        return None;
    }
    let (width, height) = (f64::from(size.width), f64::from(size.height));
    let scale = (width / image_width).min(height / image_height);
    let scaled_width = image_width * scale;
    let scaled_height = image_height * scale;
    Some(Letterbox {
        x: (width - scaled_width) / 2.0,
        y: (height - scaled_height) / 2.0,
        width: scaled_width,
        height: scaled_height,
    })
}

#[cfg(test)]
mod tests;
