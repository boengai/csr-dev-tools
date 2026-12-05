//! `containCrop`: holding a crop to the image, the minimum size and the aspect.

use super::geometry::{Crop, Handle, Limits};

/// `containCrop`: the crop pulled inside the image, at least the minimum size,
/// and for a fixed aspect at that aspect, moving the side opposite the handle.
pub(super) fn contain(
    crop: Crop,
    aspect: Option<f64>,
    ord: Handle,
    limits: &Limits,
    (min_w, min_h): (f64, f64),
) -> Crop {
    let (image_w, image_h) = (limits.image.width, limits.image.height);
    let mut held = crop;
    let (mut low_w, mut low_h) = (min_w.min(image_w), min_h.min(image_h));
    let (mut high_w, mut high_h) = (image_w, image_h);
    if let Some(aspect) = aspect {
        if aspect > 1.0 {
            low_w = if min_h == 0.0 { low_w } else { min_h * aspect };
            low_h = low_w / aspect;
            high_w = image_w * aspect;
        } else {
            low_h = if min_w == 0.0 { low_h } else { min_w / aspect };
            low_w = low_h * aspect;
            high_h = image_h / aspect;
        }
    }
    if held.y < 0.0 {
        held.height = (held.height + held.y).max(low_h);
        held.y = 0.0;
    }
    if held.x < 0.0 {
        held.width = (held.width + held.x).max(low_w);
        held.x = 0.0;
    }
    let over_x = image_w - (held.x + held.width);
    if over_x < 0.0 {
        held.x = held.x.min(image_w - low_w);
        held.width += over_x;
    }
    let over_y = image_h - (held.y + held.height);
    if over_y < 0.0 {
        held.y = held.y.min(image_h - low_h);
        held.height += over_y;
    }
    let west = matches!(ord, Handle::Sw | Handle::Nw);
    let north = matches!(ord, Handle::Nw | Handle::Ne);
    if held.width < low_w {
        if west {
            held.x -= low_w - held.width;
        }
        held.width = low_w;
    }
    if held.height < low_h {
        if north {
            held.y -= low_h - held.height;
        }
        held.height = low_h;
    }
    if held.width > high_w {
        if west {
            held.x -= high_w - held.width;
        }
        held.width = high_w;
    }
    if held.height > high_h {
        if north {
            held.y -= high_h - held.height;
        }
        held.height = high_h;
    }
    if let Some(aspect) = aspect {
        let now = held.width / held.height;
        if now < aspect {
            let height = (held.width / aspect).max(low_h);
            if north {
                held.y -= height - held.height;
            }
            held.height = height;
        } else if now > aspect {
            let width = (held.height * aspect).max(low_w);
            if west {
                held.x -= width - held.width;
            }
            held.width = width;
        }
    }
    held
}
