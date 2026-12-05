//! The crop box's arithmetic, `react-image-crop` 11.1.2's `containCrop`,
//! `nudgeCrop` and the two moves of `ReactCrop` (`dragCrop`, `resizeCrop`),
//! in pixels of the image as it is shown. Nothing here touches the page.

/// A rectangle in pixels of the image as shown, from its top left corner.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Crop {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

/// The size of the image as shown.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Size {
    pub width: f64,
    pub height: f64,
}

/// A handle, named for the side or corner of the crop it moves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Handle {
    N,
    Ne,
    E,
    Se,
    S,
    Sw,
    W,
    Nw,
}

impl Handle {
    /// The four on a side move one side, the four at a corner move two.
    pub(super) const ALL: [Self; 8] = [
        Self::Nw,
        Self::N,
        Self::Ne,
        Self::E,
        Self::Se,
        Self::S,
        Self::Sw,
        Self::W,
    ];

    pub(super) fn is_corner(self) -> bool {
        matches!(self, Self::Nw | Self::Ne | Self::Se | Self::Sw)
    }

    pub(super) fn is_x(self) -> bool {
        matches!(self, Self::E | Self::W)
    }

    pub(super) fn on_west(self) -> bool {
        matches!(self, Self::Nw | Self::W | Self::Sw)
    }

    pub(super) fn on_north(self) -> bool {
        matches!(self, Self::Nw | Self::N | Self::Ne)
    }
}

/// What a crop is held to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Limits {
    pub(super) image: Size,
    /// Width over height, or `None` for any.
    pub(super) aspect: Option<f64>,
    pub(super) min_width: f64,
    pub(super) min_height: f64,
}

impl Limits {
    /// The smallest crop in each direction, `resolveMinDimensions`: no more than
    /// the image, and for a fixed aspect the two agree.
    pub(super) fn minimum(&self) -> (f64, f64) {
        let width = self.min_width.min(self.image.width);
        let height = self.min_height.min(self.image.height);
        match self.aspect {
            Some(aspect) if width != 0.0 || height != 0.0 => {
                if aspect > 1.0 {
                    if width == 0.0 {
                        (height * aspect, height)
                    } else {
                        (width, width / aspect)
                    }
                } else if height == 0.0 {
                    (width, width / aspect)
                } else {
                    (height * aspect, height)
                }
            }
            _ => (width, height),
        }
    }
}

pub(super) fn clamp(value: f64, low: f64, high: f64) -> f64 {
    value.max(low).min(high)
}

pub(super) use super::drag::{Drag, Grab};
pub(super) use super::keys::{Arrow, nudged, resized_by_key};
