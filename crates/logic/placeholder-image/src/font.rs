//! The font the text is drawn in, which shrinks until the text fits.

use logic_aspect_ratio::to_js_string;

/// The share of the width the text may take.
pub(crate) const FITS: f64 = 0.8;

/// The smallest font there is.
pub(crate) const SMALLEST: f64 = 10.0;

/// The most a size is made smaller: an eighth of the longest side is at most
/// 512, and a size of 10 or less is not made smaller. The bound is what ends the
/// loop for any `measure`.
pub(crate) const SHRINKS: u32 = 512;

/// `bold <size>px sans-serif`, a size written as JavaScript writes a number.
pub fn css_font(size: f64) -> String {
    format!("bold {}px sans-serif", to_js_string(size))
}

/// The size of the font that fits `text` on the canvas, `main`'s
/// `autoSizeFont`: an eighth of the shorter side, made one smaller until the
/// width `measure` gives for it fits, and never below 10. `measure` is given
/// the size and says how wide the text is in it (the canvas sets the font, then
/// measures). An error from it is the answer.
pub fn canvas_font_size<E>(
    width: u32,
    height: u32,
    mut measure: impl FnMut(f64) -> Result<f64, E>,
) -> Result<f64, E> {
    let mut size = f64::from(width.min(height)) / 8.0;
    let mut measured = measure(size)?;
    for _ in 0..SHRINKS {
        let too_wide = measured > f64::from(width) * FITS;
        if !too_wide || size <= SMALLEST {
            break;
        }
        size -= 1.0;
        measured = measure(size)?;
    }
    Ok(size.max(SMALLEST))
}
