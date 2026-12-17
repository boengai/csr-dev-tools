//! Where the image sits in each asset: the arithmetic of `main`'s
//! `generateSplashScreen` and `generatePwaIcon`, in the same order, so the
//! doubles are the same to the last bit.

use crate::MASKABLE_SAFE_ZONE_RATIO;

/// A rectangle in canvas pixels, fractions kept.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

/// `fitted` of one image, centred in a square or a screen, `scale` of the way
/// to the edge. `main` writes it out in both functions.
fn centred(canvas: (f64, f64), room: (f64, f64), natural: (u32, u32), image_scale: f64) -> Rect {
    let (image_width, image_height) = (f64::from(natural.0), f64::from(natural.1));
    let scale = (room.0 / image_width).min(room.1 / image_height) * image_scale;
    let scaled_width = image_width * scale;
    let scaled_height = image_height * scale;
    Rect {
        x: (canvas.0 - scaled_width) / 2.0,
        y: (canvas.1 - scaled_height) / 2.0,
        width: scaled_width,
        height: scaled_height,
    }
}

/// The image on a splash screen of `canvas` pixels, `image_scale` of the way to
/// the nearer edge. `None` for an image with no size of its own (an SVG with
/// no `width` and `height`): `main` draws nothing for it, and the screen is
/// the background alone.
pub fn splash_rect(canvas: (u32, u32), natural: (u32, u32), image_scale: f64) -> Option<Rect> {
    if natural.0 == 0 || natural.1 == 0 {
        return None;
    }
    let size = (f64::from(canvas.0), f64::from(canvas.1));
    Some(centred(size, size, natural, image_scale))
}

/// The image on an icon `size` pixels square. A maskable icon keeps the image
/// in the safe zone, the middle 80%, so a mask of any shape leaves it whole.
pub fn icon_rect(size: u32, natural: (u32, u32), maskable: bool, image_scale: f64) -> Option<Rect> {
    if natural.0 == 0 || natural.1 == 0 {
        return None;
    }
    let size = f64::from(size);
    let room = if maskable {
        size * MASKABLE_SAFE_ZONE_RATIO
    } else {
        size
    };
    Some(centred((size, size), (room, room), natural, image_scale))
}

/// `Number(text) / 100`, as `main` reads the Image Scale control (its text
/// is the range's value, or what was typed in its number box): an empty box is
/// 0 and anything that is not a number is not one, so nothing is drawn.
pub fn image_scale(text: &str) -> f64 {
    let text = text.trim();
    let number = if text.is_empty() {
        0.0
    } else {
        text.parse::<f64>()
            .ok()
            .filter(|number| number.is_finite())
            .unwrap_or(f64::NAN)
    };
    number / 100.0
}

/// The dashed circle of the preview's maskable icon: dark on a light
/// background and light on a dark one (`main`'s `computeSafeZoneBorder`).
/// Anything but `#rrggbb` has no luminance, so it is the light one.
pub fn safe_zone_border(background: &str) -> &'static str {
    let hex = background.strip_prefix('#').unwrap_or(background);
    let channel = |from: usize| {
        hex.get(from..from + 2)
            .and_then(|pair| u8::from_str_radix(pair, 16).ok())
            .map_or(f64::NAN, f64::from)
    };
    let luminance = (0.299 * channel(0) + 0.587 * channel(2) + 0.114 * channel(4)) / 255.0;
    if luminance > 0.5 {
        "rgba(0,0,0,0.5)"
    } else {
        "rgba(255,255,255,0.6)"
    }
}
