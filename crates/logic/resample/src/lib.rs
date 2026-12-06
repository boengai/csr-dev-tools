//! Pillow-faithful image reductions (ADR-0025): a port of `src/utils/resample.ts`
//! and of the decisions in `src/utils/canvas.ts` that need no canvas.
//!
//! [`resample_rgba`] is Pillow's `Image.resize(size, LANCZOS, box,
//! reducing_gap)` on RGBA bytes: an optional integer box-average
//! pre-reduction, then two separable passes with a kernel whose support widens
//! with the reduction ratio, 22-bit fixed-point weights, an 8-bit
//! intermediate, premultiplied alpha and float32 box edges. Its output is the
//! bytes React's `resample.ts` gives, which are Pillow's (`tests/pillow.rs`,
//! `tests/corpus.rs`).
//!
//! The rest is what `createScaledDrawer` decides before it touches a canvas:
//! which draws are reductions ([`plan_scaled_draw`]), how an overhanging
//! source is clipped ([`clip_to_image`]) and how a big image is read in tiles
//! ([`plan_read_tiles`], [`read_image_pixels`]). [`WholeDrawer`] joins the plan, the read and the reduction
//! for one whole image drawn into many rectangles. Painting stays with
//! `platform::image`, whose `Pixels` bridge with
//! `RgbaPixels::new(p.width(), p.height(), p.into_rgba())` and whose `Rect` has
//! the same fields as [`Rect`]. This crate takes neither browser crates nor
//! `platform` (ADR-0035).
//!
//! The kernel takes `f64::sin`. The corpus ran on the host, whose `sin` agrees
//! with V8's `Math.sin` on every input it holds; on `wasm32` `sin` is Rust's
//! `libm`, an fdlibm port like V8's, and no test here runs on that target.

mod alpha;
mod drawer;
mod kernel;
mod num;
mod passes;
mod pixels;
mod plan;
mod read;
mod reduce;
mod resample;

pub use drawer::{DrawError, WholeDraw, WholeDrawer};
pub use pixels::{PreparedPixels, Rect, RgbaPixels, Size};
pub use plan::{
    ClippedDraw, Point, ScaledDrawPlan, Tile, clip_to_image, plan_read_tiles, plan_scaled_draw,
};
pub use read::{ReadError, read_image_pixels};
pub use reduce::ReduceCache;
pub use resample::{ResampleError, ResampleOptions, prepare, resample_prepared, resample_rgba};
