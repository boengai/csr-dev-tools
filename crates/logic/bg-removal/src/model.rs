//! `MODNet` on tract. tract cannot keep height and width open through the model's
//! `Resize` of scale 0.5, so the parsed model is kept and a plan is built for
//! each new input size; the last one is kept.

use std::fmt;
use std::io::Cursor;
use std::sync::Arc;

use tract_onnx::prelude::*;

use crate::Size;

/// Why there is no model or no mask. The text is tract's.
#[derive(Debug)]
pub enum Error {
    /// The bytes are not a model tract can read.
    Load(String),
    /// The model did not run on this input.
    Run(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Load(why) => write!(f, "Failed to load the model: {why}"),
            Self::Run(why) => write!(f, "Background removal failed: {why}"),
        }
    }
}

/// A parsed model, from one 1×3×H×W image to one 1×1×H×W mask.
pub struct Model {
    parsed: InferenceModel,
    plan: Option<(Size, Arc<TypedSimplePlan>)>,
}

impl Model {
    /// Reads an ONNX model.
    pub fn parse(onnx: &[u8]) -> Result<Self, Error> {
        let parsed = tract_onnx::onnx()
            .model_for_read(&mut Cursor::new(onnx))
            .map_err(|e| Error::Load(format!("{e:#}")))?;
        // tract aborts when it is given the shape of an input there is not.
        if parsed.inputs.len() != 1 {
            return Err(Error::Load(format!(
                "the model takes {} inputs, not one image",
                parsed.inputs.len()
            )));
        }
        Ok(Self { parsed, plan: None })
    }

    /// Runs the model on `tensor`, three planes of `size`, and returns one value
    /// a pixel.
    pub fn run(&mut self, tensor: &[f32], size: Size) -> Result<Vec<f32>, Error> {
        let failed = |e: TractError| Error::Run(format!("{e:#}"));
        // A zero side makes tract abort while it optimises, which in wasm is a trap.
        if size.area() == 0 || size.area().checked_mul(3) != Some(tensor.len()) {
            return Err(Error::Run(format!(
                "{} values are not a {}×{} image",
                tensor.len(),
                size.width,
                size.height
            )));
        }
        let plan = self.plan_for(size).map_err(failed)?;
        let shape = [1, 3, size.height as usize, size.width as usize];
        let input = Tensor::from_shape(&shape, tensor).map_err(failed)?;
        let outputs = plan.run(tvec!(input.into_tvalue())).map_err(failed)?;
        let mask = outputs
            .first()
            .ok_or_else(|| Error::Run("the model has no output".to_owned()))?
            .to_plain_array_view::<f32>()
            .map_err(failed)?;
        // The shape and not only the count: a mask turned on its side has as
        // many values.
        if mask.shape() != [1, 1, size.height as usize, size.width as usize] {
            return Err(Error::Run(format!(
                "the model's output is {:?}, not one value a pixel",
                mask.shape()
            )));
        }
        Ok(mask.iter().copied().collect())
    }

    fn plan_for(&mut self, size: Size) -> TractResult<Arc<TypedSimplePlan>> {
        if let Some((of, plan)) = &self.plan
            && *of == size
        {
            return Ok(Arc::clone(plan));
        }
        // The old plan goes first: wasm memory never shrinks, so two plans at
        // once would raise its peak for good.
        self.plan = None;
        let shape = [1, 3, size.height as usize, size.width as usize];
        let plan = self
            .parsed
            .clone()
            .with_input_fact(0, f32::fact(shape).into())?
            .into_optimized()?
            .into_runnable()?;
        self.plan = Some((size, Arc::clone(&plan)));
        Ok(plan)
    }
}

#[cfg(test)]
mod tests;
