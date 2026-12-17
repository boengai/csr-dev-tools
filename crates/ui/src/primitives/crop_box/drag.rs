//! What a press grabs and how the crop follows the pointer, `ReactCrop`'s
//! `onCropPointerDown`, `dragCrop` and `resizeCrop`.

use super::contain::contain;
use super::geometry::{Crop, Handle, Limits, clamp};

/// What a press grabbed: the image, where a new crop is drawn, the crop, or one
/// of its handles.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Grab {
    Draw,
    Move,
    Handle(Handle),
}

/// What a person is dragging: the crop, a handle, or a new crop they draw.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Drag {
    /// The pointer when it went down, in the image's pixels, moved so that a
    /// resize measures from the corner opposite the handle.
    pub(super) start: (f64, f64),
    /// The crop's top left, or the corner opposite the handle.
    pub(super) start_crop: (f64, f64),
    pub(super) resize: bool,
    pub(super) ord: Option<Handle>,
}

impl Drag {
    /// The pointer went down at `pointer` (the image's pixels) to `grab`.
    pub(super) fn begin(pointer: (f64, f64), crop: Crop, grab: Grab) -> Self {
        let ord = match grab {
            Grab::Draw => {
                return Self {
                    start: pointer,
                    start_crop: pointer,
                    resize: true,
                    ord: None,
                };
            }
            Grab::Move => {
                return Self {
                    start: pointer,
                    start_crop: (crop.x, crop.y),
                    resize: false,
                    ord: None,
                };
            }
            Grab::Handle(ord) => ord,
        };
        let (right, bottom) = (crop.x + crop.width, crop.y + crop.height);
        // The corner the handle sits on, and the one across from it, which stays.
        let (corner, anchor) = match ord {
            Handle::Ne | Handle::E => ((right, crop.y), (crop.x, bottom)),
            Handle::Se | Handle::S => ((right, bottom), (crop.x, crop.y)),
            Handle::Sw | Handle::W => ((crop.x, bottom), (right, crop.y)),
            Handle::Nw | Handle::N => ((crop.x, crop.y), (right, bottom)),
        };
        Self {
            start: (
                anchor.0 + pointer.0 - corner.0,
                anchor.1 + pointer.1 - corner.1,
            ),
            start_crop: anchor,
            resize: true,
            ord: Some(ord),
        }
    }

    /// The crop with the pointer at `pointer`, held inside the image.
    pub(super) fn crop_at(&self, pointer: (f64, f64), crop: Crop, limits: &Limits) -> Crop {
        if self.resize {
            self.resized(pointer, crop, limits)
        } else {
            Crop {
                x: clamp(
                    self.start_crop.0 + pointer.0 - self.start.0,
                    0.0,
                    limits.image.width - crop.width,
                ),
                y: clamp(
                    self.start_crop.1 + pointer.1 - self.start.1,
                    0.0,
                    limits.image.height - crop.height,
                ),
                ..crop
            }
        }
    }

    fn resized(&self, pointer: (f64, f64), crop: Crop, limits: &Limits) -> Crop {
        let (min_w, min_h) = limits.minimum();
        let region = self.region(pointer, min_w, min_h);
        let side = self.ord.unwrap_or(region);
        let mut dx = pointer.0 - self.start.0;
        let mut dy = pointer.1 - self.start.1;
        if (min_w != 0.0 && side == Handle::Nw) || matches!(side, Handle::W | Handle::Sw) {
            dx = dx.min(-min_w);
        }
        if (min_h != 0.0 && side == Handle::Nw) || matches!(side, Handle::N | Handle::Ne) {
            dy = dy.min(-min_h);
        }
        let aspect = limits.aspect;
        let (sx, sy) = self.start_crop;
        let mut asked = Crop::default();
        match region {
            Handle::Ne => {
                asked.x = sx;
                asked.width = dx;
                asked.height = aspect.map_or_else(|| dy.abs(), |a| asked.width / a);
                asked.y = sy - asked.height;
            }
            Handle::Se => {
                asked.x = sx;
                asked.y = sy;
                asked.width = dx;
                asked.height = aspect.map_or(dy, |a| asked.width / a);
            }
            Handle::Sw => {
                asked.x = sx + dx;
                asked.y = sy;
                asked.width = dx.abs();
                asked.height = aspect.map_or(dy, |a| asked.width / a);
            }
            _ => {
                asked.x = sx + dx;
                asked.width = dx.abs();
                if let Some(a) = aspect {
                    asked.height = asked.width / a;
                    asked.y = sy - asked.height;
                } else {
                    asked.height = dy.abs();
                    asked.y = sy + dy;
                }
            }
        }
        let held = contain(asked, aspect, region, limits, (min_w, min_h));
        let mut next = if aspect.is_some() || side.is_corner() {
            held
        } else if side.is_x() {
            Crop {
                x: held.x,
                width: held.width,
                ..crop
            }
        } else {
            Crop {
                y: held.y,
                height: held.height,
                ..crop
            }
        };
        next.x = clamp(next.x, 0.0, limits.image.width - next.width);
        next.y = clamp(next.y, 0.0, limits.image.height - next.height);
        next
    }

    /// Which corner the pointer is dragging: the handle's, or for a new crop
    /// the one on the side of the start the pointer is on.
    fn region(&self, pointer: (f64, f64), min_w: f64, min_h: f64) -> Handle {
        let north = match self.ord {
            Some(ord) if min_h != 0.0 => ord.on_north(),
            _ => pointer.1 < self.start_crop.1,
        };
        let west = match self.ord {
            Some(ord) if min_w != 0.0 => ord.on_west(),
            _ => pointer.0 < self.start_crop.0,
        };
        match (west, north) {
            (true, true) => Handle::Nw,
            (true, false) => Handle::Sw,
            (false, true) => Handle::Ne,
            (false, false) => Handle::Se,
        }
    }
}
