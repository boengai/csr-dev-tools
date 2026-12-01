//! `prepareRgba`, `resamplePrepared` and `resampleRgba` in `src/utils/resample.ts`:
//! Pillow's `Image.resize(size, LANCZOS, box, reducing_gap)`.

use std::cmp::Ordering;
use std::fmt;

use crate::alpha::{is_opaque, premultiply, unpremultiply};
use crate::num::{ceil, float, signed, trunc, unsigned};
use crate::passes::{Region, Source, lanczos};
use crate::pixels::{PreparedPixels, Rect, RgbaPixels, byte_len};
use crate::reduce::{Bounds, ReduceCache, ReduceKey, factor, reduce_blocks};

const LANCZOS_SUPPORT: f64 = 3.0;
/// Absorbs float error in caller-computed boxes (e.g. `x + width` of a centred crop).
const BOX_EPSILON: f64 = 1e-6;

/// Why a resample was refused. The messages are React's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResampleError {
    /// The target width or height is 0. (React also refuses a fraction; a `u32` has none.)
    InvalidSize,
    /// The reducing gap is below 1 or not a number.
    InvalidReducingGap,
    /// The box has no size, starts outside the source or ends beyond it.
    InvalidBox,
    /// The result, or a pass's buffer, is longer than a buffer can be. React
    /// throws a `RangeError` for it.
    TooLarge,
}

impl fmt::Display for ResampleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::InvalidSize => {
                "Invalid resample size: width and height must be positive integers"
            }
            Self::InvalidReducingGap => "Invalid reducing gap: it must be 1 or greater",
            Self::InvalidBox => {
                "Invalid resample box: it must have a positive size and lie within the source"
            }
            Self::TooLarge => "The resampled image is too large",
        })
    }
}

impl std::error::Error for ResampleError {}

/// React's `ResampleOptions`.
#[derive(Debug, Default)]
pub struct ResampleOptions<'a> {
    /// Pillow's `reducing_gap`: first shrink by an integer factor with a box
    /// average, leaving at least this ratio for the Lanczos pass. Pillow
    /// documents 3 or more as indistinguishable from a full Lanczos pass in
    /// most cases. `None` skips the reduction.
    pub reducing_gap: Option<f64>,
    /// A memo of reductions, shared across resamples of the same prepared source.
    pub reduce_cache: Option<&'a mut ReduceCache>,
}

/// Prepares `source` for any number of [`resample_prepared`] calls (one source,
/// many icon sizes): premultiplies alpha unless the image is opaque. It takes
/// the buffer, so it premultiplies in place (React's `inPlace: true`); clone
/// the source first to keep it.
pub fn prepare(mut source: RgbaPixels) -> PreparedPixels {
    let opaque = is_opaque(&source.rgba);
    if !opaque {
        premultiply(&mut source.rgba);
    }
    PreparedPixels {
        pixels: source,
        opaque,
    }
}

/// The box's edges in the source and the reduction that spares the filter work.
struct Plan {
    region: Region,
    reduction: Option<(ReduceKey, Region)>,
}

/// Whether to reduce first, and if so by how much and where the box then lies.
fn plan_reduction(source: &RgbaPixels, region: Rect, size: (u32, u32), gap: Option<f64>) -> Plan {
    let x0 = region.x;
    let y0 = region.y;
    let x1 = (region.x + region.width).min(f64::from(source.width()));
    let y1 = (region.y + region.height).min(f64::from(source.height()));
    let whole = Region { x0, x1, y0, y1 };
    let Some(gap) = gap else {
        return Plan {
            region: whole,
            reduction: None,
        };
    };

    let x_scale = factor((x1 - x0) / f64::from(size.0) / gap);
    let y_scale = factor((y1 - y0) / f64::from(size.1) / gap);
    if x_scale <= 1 && y_scale <= 1 {
        return Plan {
            region: whole,
            reduction: None,
        };
    }

    // Pillow's `_get_safe_box`: the box plus the pixels Lanczos may read around it.
    let support_x = (LANCZOS_SUPPORT - 0.5) * ((x1 - x0) / f64::from(size.0));
    let support_y = (LANCZOS_SUPPORT - 0.5) * ((y1 - y0) / f64::from(size.1));
    let columns = signed(source.columns());
    let rows = signed(source.rows());
    let safe = Bounds {
        x0: unsigned(trunc(x0 - support_x)),
        x1: unsigned(ceil(x1 + support_x).min(columns)),
        y0: unsigned(trunc(y0 - support_y)),
        y1: unsigned(ceil(y1 + support_y).min(rows)),
    };
    let key = ReduceKey {
        x_scale,
        y_scale,
        bounds: safe,
    };
    let (safe_x0, safe_y0) = (float(safe.x0), float(safe.y0));
    let (x_scale, y_scale) = (float(x_scale), float(y_scale));
    let reduced = Region {
        x0: (x0 - safe_x0) / x_scale,
        x1: (x1 - safe_x0) / x_scale,
        y0: (y0 - safe_y0) / y_scale,
        y1: (y1 - safe_y0) / y_scale,
    };
    Plan {
        region: whole,
        reduction: Some((key, reduced)),
    }
}

/// Resamples `region` of a prepared source (fractional edges allowed) to
/// `width` × `height`, as straight-alpha pixels. Pixels just outside the box
/// but inside the source feed the filter at the box edges, as in Pillow.
pub fn resample_prepared(
    source: &PreparedPixels,
    region: Rect,
    width: u32,
    height: u32,
    options: ResampleOptions<'_>,
) -> Result<RgbaPixels, ResampleError> {
    resample_pixels(&source.pixels, region, width, height, options)
}

fn check_size(width: u32, height: u32) -> Result<(), ResampleError> {
    if width == 0 || height == 0 {
        Err(ResampleError::InvalidSize)
    } else {
        Ok(())
    }
}

/// Whether the result and the buffers of the passes can exist: the result,
/// and the pass-one buffer of either order, which holds at most the other
/// axis of the source.
fn buffers_fit(width: u32, height: u32, source_width: u32, source_height: u32) -> bool {
    byte_len(width, height).is_some()
        && byte_len(width, source_height).is_some()
        && byte_len(source_width, height).is_some()
}

/// `source` is prepared: premultiplied unless it is opaque.
fn resample_pixels(
    source: &RgbaPixels,
    region: Rect,
    width: u32,
    height: u32,
    options: ResampleOptions<'_>,
) -> Result<RgbaPixels, ResampleError> {
    check_size(width, height)?;
    if let Some(gap) = options.reducing_gap
        && !matches!(
            gap.partial_cmp(&1.0),
            Some(Ordering::Greater | Ordering::Equal)
        )
    {
        return Err(ResampleError::InvalidReducingGap);
    }
    let inside = region.width > 0.0
        && region.height > 0.0
        && region.x >= 0.0
        && region.y >= 0.0
        && region.x + region.width <= f64::from(source.width()) + BOX_EPSILON
        && region.y + region.height <= f64::from(source.height()) + BOX_EPSILON;
    if !inside {
        return Err(ResampleError::InvalidBox);
    }

    if !buffers_fit(width, height, source.width(), source.height()) {
        return Err(ResampleError::TooLarge);
    }

    let plan = plan_reduction(source, region, (width, height), options.reducing_gap);
    let own;
    let (pixels, view) = match (plan.reduction, options.reduce_cache) {
        (None, _) => (source, plan.region),
        (Some((key, reduced_region)), cache) => {
            let reduce = || {
                reduce_blocks(
                    source.rgba(),
                    source.columns(),
                    key.bounds,
                    key.x_scale,
                    key.y_scale,
                )
            };
            let reduced = if let Some(cache) = cache {
                cache.get_or_reduce(key, reduce)
            } else {
                own = reduce();
                &own
            };
            (reduced, reduced_region)
        }
    };

    let (out_width, out_height) = (width as usize, height as usize);
    let source_view = Source {
        data: pixels.rgba(),
        width: pixels.columns(),
        height: pixels.rows(),
    };
    let mut out = lanczos(source_view, view, out_width, out_height);
    // Even for opaque sources: Pillow's reduce() can lower alpha to 254 (and then un-premultiplies).
    unpremultiply(&mut out);
    Ok(RgbaPixels::from_grid(out_width, out_height, out))
}

/// Resamples `region` of `source` to `width` × `height` (see [`resample_prepared`]).
/// `source` is not modified.
#[expect(
    clippy::float_cmp,
    reason = "the identity box is exactly the whole image, as in React"
)]
pub fn resample_rgba(
    source: &RgbaPixels,
    region: Rect,
    width: u32,
    height: u32,
    options: ResampleOptions<'_>,
) -> Result<RgbaPixels, ResampleError> {
    check_size(width, height)?;
    let is_identity = width == source.width()
        && height == source.height()
        && region.x == 0.0
        && region.y == 0.0
        && region.width == f64::from(width)
        && region.height == f64::from(height);
    // Pillow returns a plain copy here, skipping the lossy premultiply round trip.
    if is_identity {
        return Ok(source.clone());
    }
    // An opaque source is already prepared: no copy to premultiply.
    if is_opaque(source.rgba()) {
        return resample_pixels(source, region, width, height, options);
    }
    resample_prepared(&prepare(source.clone()), region, width, height, options)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_result_and_each_pass_buffer_must_be_able_to_exist() {
        assert!(buffers_fit(100, 100, 5000, 5000));
        // Each of the three buffers alone, with sizes that overflow `u64` only for it.
        assert!(!buffers_fit(u32::MAX, u32::MAX, 1, 1));
        assert!(!buffers_fit(u32::MAX, 1, 1, u32::MAX));
        assert!(!buffers_fit(1, u32::MAX, u32::MAX, 1));
    }
}
