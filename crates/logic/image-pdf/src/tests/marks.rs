//! Where the marks of a rendered picture sit: `main`'s `readMarks` over a
//! [`Raster`], and the picture it reads.

#![expect(
    clippy::cast_precision_loss,
    reason = "pixel counts of a page a few hundred points wide"
)]

use super::render::Raster;

/// The marked picture the browser tests draw: grey, a red square at the stored
/// top left and a blue one at the stored top right.
pub(crate) fn marked(u: u32, v: u32, w: u32, h: u32) -> [u8; 3] {
    let mark = (w.min(h) + 1) / 3;
    if v < mark && u < mark {
        [255, 0, 0]
    } else if v < mark && u >= w - mark {
        [0, 0, 255]
    } else {
        [128, 128, 128]
    }
}

/// A box of the page, in points from its top left corner.
#[derive(Clone, Copy)]
pub(crate) struct Crop {
    pub(crate) x0: usize,
    pub(crate) x1: usize,
    pub(crate) y0: usize,
    pub(crate) y1: usize,
}

/// Where the marks sit: the quarter of the picture's own box that holds each,
/// and the box's centre and size.
#[derive(Debug)]
pub(crate) struct Marks {
    pub(crate) red: &'static str,
    pub(crate) blue: &'static str,
    pub(crate) cx: f64,
    pub(crate) cy: f64,
    pub(crate) width: f64,
    pub(crate) height: f64,
}

#[derive(Default)]
struct Centroid {
    n: f64,
    x: f64,
    y: f64,
}

impl Centroid {
    fn add(&mut self, x: usize, y: usize) {
        self.n += 1.0;
        self.x += x as f64;
        self.y += y as f64;
    }

    fn corner(&self, middle: (f64, f64)) -> &'static str {
        if self.n == 0.0 {
            return "none";
        }
        match (self.y / self.n < middle.1, self.x / self.n < middle.0) {
            (true, true) => "tl",
            (true, false) => "tr",
            (false, true) => "bl",
            (false, false) => "br",
        }
    }
}

impl Raster {
    /// `main`'s `readMarks`, over `crop` or the whole page.
    pub(crate) fn marks(&self, crop: Option<Crop>) -> Marks {
        let crop = crop.unwrap_or(Crop {
            x0: 0,
            x1: self.width,
            y0: 0,
            y1: self.height,
        });
        let (mut min_x, mut min_y, mut max_x, mut max_y) = (usize::MAX, usize::MAX, 0, 0);
        let (mut red, mut blue) = (Centroid::default(), Centroid::default());
        for y in crop.y0..crop.y1 {
            for x in crop.x0..crop.x1 {
                let [r, g, b] = self.rgb[y * self.width + x];
                let sum = u32::from(r) + u32::from(g) + u32::from(b);
                if sum < 690 {
                    (min_x, max_x) = (min_x.min(x), max_x.max(x));
                    (min_y, max_y) = (min_y.min(y), max_y.max(y));
                }
                if r > 170 && g < 90 && b < 90 {
                    red.add(x, y);
                }
                if b > 170 && r < 90 && g < 90 {
                    blue.add(x, y);
                }
            }
        }
        let middle = (
            (min_x + max_x) as f64 / 2.0 - crop.x0 as f64,
            (min_y + max_y) as f64 / 2.0 - crop.y0 as f64,
        );
        let local = |centroid: &Centroid| {
            let shifted = Centroid {
                n: centroid.n,
                x: centroid.x - centroid.n * crop.x0 as f64,
                y: centroid.y - centroid.n * crop.y0 as f64,
            };
            shifted.corner(middle)
        };
        Marks {
            red: local(&red),
            blue: local(&blue),
            cx: (min_x + max_x) as f64 / 2.0 + 0.5,
            cy: (min_y + max_y) as f64 / 2.0 + 0.5,
            width: (max_x - min_x + 1) as f64,
            height: (max_y - min_y + 1) as f64,
        }
    }
}
