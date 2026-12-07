//! The arithmetic transformers.js does on pixels, to its rounding. Every buffer
//! of pixels is RGBA, four bytes a pixel, as a canvas gives and takes it.

use std::ops::RangeInclusive;

use crate::Size;

/// `rgb()`, then back to the RGBA a canvas takes: the colours stay and every
/// pixel becomes opaque. The image's own transparency does not reach the model
/// or the result.
pub fn make_opaque(rgba: &mut [u8]) {
    for [_, _, _, alpha] in rgba.as_chunks_mut::<4>().0 {
        *alpha = u8::MAX;
    }
}

/// The model's input from `rgba`, already `size`: each colour rescaled by
/// 1/255, then `(x - 0.5) / 0.5`, each step rounded to `f32` as a JavaScript
/// `Float32Array` rounds it, and the three colours as three planes. `None` when
/// `rgba` is not `size`'s pixels.
pub fn tensor(rgba: &[u8], size: Size) -> Option<Vec<f32>> {
    if size.area().checked_mul(4) != Some(rgba.len()) {
        return None;
    }
    let mut planes = Vec::with_capacity(size.area() * 3);
    let (colours, _) = rgba.as_chunks::<4>();
    planes.extend(colours.iter().map(|&[red, _, _, _]| normalised(red)));
    planes.extend(colours.iter().map(|&[_, green, _, _]| normalised(green)));
    planes.extend(colours.iter().map(|&[_, _, blue, _]| normalised(blue)));
    Some(planes)
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "the rounding to f32 is the JavaScript one this copies"
)]
fn normalised(value: u8) -> f32 {
    let rescaled = (f64::from(value) * 0.003_921_568_627_450_98) as f32;
    ((f64::from(rescaled) - 0.5) / 0.5) as f32
}

/// The mask's pixels, grey and opaque, from the model's output: a sigmoid if the
/// output leaves 0 to 1, then times 255 and cut to a byte, as
/// `Uint8Array.from` cuts it.
pub fn grey_mask(output: &[f32]) -> Vec<u8> {
    /// The values that are a mask as they are: 0 to 1, and a rounding error.
    const PLAIN: RangeInclusive<f64> = -1e-5..=1.0 + 1e-5;
    // A NaN is not outside, as `main`'s two comparisons do not find it.
    let squash = output
        .iter()
        .map(|&x| f64::from(x))
        .any(|x| !x.is_nan() && !PLAIN.contains(&x));
    output
        .iter()
        .flat_map(|&x| {
            let grey = byte(if squash { sigmoid(x) } else { x });
            [grey, grey, grey, u8::MAX]
        })
        .collect()
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "the rounding to f32 is the JavaScript one this copies"
)]
fn sigmoid(x: f32) -> f32 {
    (1.0 / (1.0 + (-f64::from(x)).exp())) as f32
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "the value is from 0 to 255 (the model's output is 0 to 1), and the cut toward zero is the one this copies"
)]
fn byte(x: f32) -> u8 {
    let scaled = (f64::from(x) * 255.0) as f32;
    scaled as u8
}

/// Makes each pixel of `image` as transparent as the same pixel of `mask` is
/// dark: its alpha is the mask's `grayscale()`. The colours stay. `None`, and
/// `image` as it was, when the two do not have the same number of bytes: a
/// shorter mask would leave the rest of the image opaque.
pub fn put_alpha(image: &mut [u8], mask: &[u8]) -> Option<()> {
    if image.len() != mask.len() {
        return None;
    }
    let pixels = image.as_chunks_mut::<4>().0.iter_mut();
    for ([_, _, _, alpha], &[red, green, blue, _]) in pixels.zip(mask.as_chunks::<4>().0) {
        *alpha = luma(red, green, blue);
    }
    Some(())
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "the weights add to 0.9999, so the sum of three bytes is from 0 to 255"
)]
fn luma(red: u8, green: u8, blue: u8) -> u8 {
    (0.2989 * f64::from(red) + 0.587 * f64::from(green) + 0.114 * f64::from(blue)).round() as u8
}

#[cfg(test)]
mod tests {
    use super::*;

    const TWO: Size = Size {
        width: 2,
        height: 1,
    };

    #[test]
    fn opaque_keeps_the_colours_and_sets_every_alpha() {
        let mut pixels = [1, 2, 3, 4, 5, 6, 7, 0];
        make_opaque(&mut pixels);
        assert_eq!(pixels, [1, 2, 3, 255, 5, 6, 7, 255]);
    }

    /// The expected values are transformers.js's own arithmetic, run in Node:
    /// `Float32Array`, `*= rescale_factor`, `(x - mean) / std`.
    #[test]
    fn the_tensor_is_three_planes_rounded_as_a_float32array_rounds() {
        let pixels = [0, 1, 128, 9, 255, 0, 0, 0];
        assert_eq!(
            tensor(&pixels, TWO),
            Some(vec![-1.0, 1.0, -0.992_156_86, -1.0, 0.003_921_628, -1.0])
        );
    }

    #[test]
    fn pixels_of_another_size_make_no_tensor() {
        assert_eq!(tensor(&[0; 4], TWO), None);
        assert_eq!(tensor(&[0; 12], TWO), None);
        // More pixels than a length can count.
        let huge = Size {
            width: u32::MAX,
            height: u32::MAX,
        };
        assert_eq!(tensor(&[], huge), None);
    }

    fn greys(output: &[f32]) -> Vec<u8> {
        let mask = grey_mask(output);
        mask.as_chunks::<4>()
            .0
            .iter()
            .map(|&[grey, ..]| grey)
            .collect()
    }

    #[test]
    fn the_mask_is_cut_toward_zero_not_rounded() {
        assert_eq!(
            greys(&[0.0, 0.5, 0.999, 1.0, 0.003_92]),
            vec![0, 127, 254, 255, 0]
        );
    }

    #[test]
    fn each_value_is_a_grey_opaque_pixel() {
        assert_eq!(grey_mask(&[0.5]), vec![127, 127, 127, 255]);
    }

    #[test]
    fn an_output_outside_0_to_1_goes_through_a_sigmoid() {
        assert_eq!(greys(&[0.0, 2.0]), vec![127, 224]);
        assert_eq!(greys(&[0.0, -2.0]), vec![127, 30]);
    }

    #[test]
    fn an_output_a_rounding_error_outside_0_to_1_does_not() {
        assert_eq!(greys(&[-0.000_001, 1.000_001]), vec![0, 255]);
    }

    #[test]
    fn a_nan_is_black_and_does_not_make_the_rest_squashed() {
        assert_eq!(greys(&[f32::NAN, 0.5]), vec![0, 127]);
    }

    #[test]
    fn the_alpha_is_the_masks_greyscale_and_the_colours_stay() {
        let mut image = [10, 20, 30, 255, 40, 50, 60, 255];
        // 0.2989·100 + 0.587·150 + 0.114·200 is 140.74; a grey is itself.
        let put = put_alpha(&mut image, &[100, 150, 200, 255, 255, 255, 255, 255]);
        assert_eq!(put, Some(()));
        assert_eq!(image, [10, 20, 30, 141, 40, 50, 60, 255]);
    }

    #[test]
    fn a_mask_of_another_length_changes_nothing() {
        let mut image = [10, 20, 30, 255, 40, 50, 60, 255];
        assert_eq!(put_alpha(&mut image, &[0, 0, 0, 255]), None);
        assert_eq!(put_alpha(&mut image, &[0; 12]), None);
        assert_eq!(image, [10, 20, 30, 255, 40, 50, 60, 255]);
    }
}
