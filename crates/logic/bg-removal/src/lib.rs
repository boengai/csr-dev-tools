//! Background removal with `MODNet` on tract (ADR-0033, tract amendment): what
//! `main` gets from `@huggingface/transformers` 4.3.1 and ONNX Runtime, without
//! the browser. The worker (`worker-bg-removal`) does what needs one: it fetches
//! the model, decodes the image and runs both resizes on a canvas, as `main`
//! does.
//!
//! In order: [`model_input_size`] says what the image is resized to,
//! [`pixels::make_opaque`] and [`pixels::tensor`] turn the resized pixels into
//! the model's input, [`Model::run`] runs it, [`pixels::grey_mask`] turns its
//! output into the mask's pixels, and [`pixels::put_alpha`] puts the mask,
//! resized back, over the image.

pub mod pixels;

mod model;
mod size;

pub use model::{Error, Model};
pub use size::{MAX_EDGE, Size, model_input_size};
