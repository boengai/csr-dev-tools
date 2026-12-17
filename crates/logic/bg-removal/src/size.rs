//! The size the model sees: `MODNet`'s preprocessor config as transformers.js
//! reads it (shortest edge 512, then each side down to a multiple of 32), with
//! the one limit `main` does not have.

/// The shorter side before rounding.
const SHORTEST_EDGE: f64 = 512.0;
/// Each side of the model's input is a multiple of this.
const DIVISOR: u32 = 32;
/// The most pixels of one band of [`Size::strips`].
const STRIP_PIXELS: u32 = 1 << 20;

/// The longest side the model is given. tract's wasm memory grows with it and
/// never shrinks: 3104×512 peaked at 913 to 946 MiB in the trial, and
/// 16384×512 at 3.55 GiB (ADR-0033, tract amendment, "Port condition"). 3104 is
/// the widest input of the trial's corpus, so every image up to an aspect ratio
/// of about 6:1 gets the input `main` gives it. A longer one is scaled down,
/// which changes its mask.
pub const MAX_EDGE: u32 = 3104;

/// A width and a height in pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Size {
    pub width: u32,
    pub height: u32,
}

impl Size {
    /// The number of pixels. In wasm a count over `usize` stays at its maximum
    /// and does not wrap round to a small one.
    pub fn area(self) -> usize {
        (self.width as usize).saturating_mul(self.height as usize)
    }

    /// The image as full-width bands, top to bottom, each `(top, rows)` of at
    /// most about a million pixels (one row, if a row is longer). The worker
    /// reads the full image from its canvases a band at a time, so a large
    /// photo is never whole in wasm memory, which would never shrink again.
    pub fn strips(self) -> impl Iterator<Item = (u32, u32)> {
        let rows = (STRIP_PIXELS / self.width.max(1)).max(1);
        (0..self.height.div_ceil(rows)).map(move |strip| {
            let top = strip * rows;
            (top, rows.min(self.height - top))
        })
    }
}

/// The model's input size for an image of `image`'s size, or `None` for an image
/// with no pixels.
pub fn model_input_size(image: Size) -> Option<Size> {
    if image.width == 0 || image.height == 0 {
        return None;
    }
    let factor =
        (SHORTEST_EDGE / f64::from(image.width)).max(SHORTEST_EDGE / f64::from(image.height));
    let width = multiple(scaled(image.width, factor));
    let height = multiple(scaled(image.height, factor));
    let longest = width.max(height);
    if longest <= MAX_EDGE {
        return Some(Size { width, height });
    }
    let capped = |side: u32| {
        let side = u64::from(side) * u64::from(MAX_EDGE) / u64::from(longest);
        multiple(u32::try_from(side).unwrap_or(MAX_EDGE))
    };
    Some(Size {
        width: capped(width),
        height: capped(height),
    })
}

/// `Math.floor(Number((side * factor).toFixed(2)))`: two decimals first, so a
/// product a rounding error below a whole number is that number.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a positive product of a side and its scale; `as` keeps what is too large at u32::MAX, which the cap then scales down"
)]
fn scaled(side: u32, factor: f64) -> u32 {
    ((f64::from(side) * factor * 100.0).round() / 100.0).floor() as u32
}

/// `side` down to a multiple of 32, and 32 at least.
fn multiple(side: u32) -> u32 {
    (side / DIVISOR).max(1) * DIVISOR
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input(width: u32, height: u32) -> Option<(u32, u32)> {
        model_input_size(Size { width, height }).map(|size| (size.width, size.height))
    }

    /// The trial's corpus, with the input transformers.js gave each (its table
    /// "Mask fidelity").
    #[test]
    fn the_corpus_gets_the_input_main_gives_it() {
        assert_eq!(input(2448, 3264), Some((512, 672)));
        assert_eq!(input(2048, 1365), Some((768, 512)));
        assert_eq!(input(4419, 2946), Some((768, 512)));
        assert_eq!(input(1290, 1689), Some((512, 640)));
        assert_eq!(input(421, 576), Some((512, 672)));
        assert_eq!(input(330, 220), Some((768, 512)));
        assert_eq!(input(8256, 5504), Some((768, 512)));
        assert_eq!(input(4096, 669), Some((3104, 512)));
    }

    #[test]
    fn a_product_just_below_a_whole_number_is_that_number() {
        // 49 × (512 / 49) is 511.99999999999994, which floor alone would make 480.
        assert_eq!(input(49, 49), Some((512, 512)));
    }

    #[test]
    fn a_square_and_a_single_pixel_are_512_by_512() {
        assert_eq!(input(1, 1), Some((512, 512)));
        assert_eq!(input(8000, 8000), Some((512, 512)));
    }

    #[test]
    fn an_image_with_no_pixels_has_no_input() {
        assert_eq!(input(0, 10), None);
        assert_eq!(input(10, 0), None);
    }

    #[test]
    fn the_longest_side_is_capped_and_the_other_follows() {
        // main would give 3136×512.
        assert_eq!(input(3136, 512), Some((3104, 480)));
        assert_eq!(input(512, 3136), Some((480, 3104)));
        assert_eq!(input(16384, 512), Some((3104, 96)));
    }

    #[test]
    fn a_side_the_cap_would_leave_under_32_is_32() {
        assert_eq!(input(100_000, 1), Some((3104, 32)));
        assert_eq!(input(1, u32::MAX), Some((32, 3104)));
    }

    fn strips(width: u32, height: u32) -> Vec<(u32, u32)> {
        Size { width, height }.strips().collect()
    }

    #[test]
    fn the_strips_cover_every_row_once_and_the_last_takes_what_is_left() {
        assert_eq!(strips(1 << 19, 5), vec![(0, 2), (2, 2), (4, 1)]);
        assert_eq!(strips(1 << 19, 4), vec![(0, 2), (2, 2)]);
        assert_eq!(strips(100, 100), vec![(0, 100)]);
    }

    #[test]
    fn a_row_longer_than_a_strip_is_a_strip_of_its_own() {
        assert_eq!(strips((1 << 20) + 1, 2), vec![(0, 1), (1, 1)]);
    }

    #[test]
    fn an_image_with_no_rows_has_no_strip() {
        assert_eq!(strips(10, 0), vec![]);
        assert_eq!(strips(0, 0), vec![]);
    }

    #[test]
    fn the_area_is_the_product() {
        assert_eq!(
            Size {
                width: 3,
                height: 5
            }
            .area(),
            15
        );
    }
}
