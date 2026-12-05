//! What the Tool's controls hold, `main`'s `CropControls` and the crop it keeps
//! beside them, and the three moments that change it.

use crate::{Aspect, Rect, Region, clamp_region, default_crop, scale_to_natural};

/// How big the image is, shown and in the file: what a crop of one is scaled by.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct View {
    /// The image as shown, `img.width` and `img.height`: whole pixels.
    pub display: (u32, u32),
    /// The file's own size, `naturalWidth` and `naturalHeight`.
    pub natural: (u32, u32),
}

/// The controls of the Tool: the aspect preset, and what is cut out.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CropState {
    pub aspect: Aspect,
    /// Known once the image is shown, `main`'s `imgRef`.
    pub view: Option<View>,
    /// The crop box's crop, in pixels of the image as shown.
    pub crop: Option<Rect>,
    /// The crop in the file's own pixels, `naturalCrop`: what the run cuts out.
    pub region: Option<Region>,
}

impl CropState {
    /// The crop in the file's own pixels, `captureNaturalCrop`.
    fn capture(view: View, crop: Rect) -> Region {
        let scaled = scale_to_natural(crop, view.display, view.natural);
        clamp_region(scaled, view.natural.0, view.natural.1)
    }

    /// `onImageLoad`: the image is shown, and the crop starts at its default.
    pub fn loaded(&mut self, view: View) {
        self.view = Some(view);
        self.reset(view);
    }

    /// The image is shown at another size (the window or the dialog changed).
    /// `main` reads `img.width` each time it scales a crop, so the crop chosen
    /// stays where it is on the screen, and the next one is scaled by the new
    /// size. The crop in the file's pixels is kept until the next one.
    pub fn resized(&mut self, display: (u32, u32)) {
        if let Some(view) = self.view.as_mut() {
            view.display = display;
        }
    }

    /// A preset's button: the crop starts again at the default of that shape. With
    /// no image yet only the preset is kept.
    pub fn choose(&mut self, aspect: Aspect) {
        self.aspect = aspect;
        if let Some(view) = self.view {
            self.reset(view);
        }
    }

    fn reset(&mut self, view: View) {
        let crop = default_crop(view.display.0, view.display.1, self.aspect.ratio());
        self.crop = Some(crop);
        self.region = Some(Self::capture(view, crop));
    }

    /// `onComplete`: the crop the box ended on. Before the image is shown there is
    /// nothing to scale it by, and `main` has no crop either.
    pub fn committed(&mut self, crop: Rect) {
        let Some(view) = self.view else {
            return;
        };
        self.crop = Some(crop);
        self.region = Some(Self::capture(view, crop));
    }

    /// What a run cuts out: the crop chosen, or before one is, the default crop
    /// of the preset in the file's own pixels. `main` makes nothing until it has
    /// a crop; this makes the default at once, which `loaded` replaces within the
    /// same second.
    pub fn region_for(&self, natural: (u32, u32)) -> Region {
        self.region.unwrap_or_else(|| {
            let crop = default_crop(natural.0, natural.1, self.aspect.ratio());
            clamp_region(
                scale_to_natural(crop, natural, natural),
                natural.0,
                natural.1,
            )
        })
    }
}
