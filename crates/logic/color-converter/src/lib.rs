//! Color Converter's state, `main`'s `src/components/feature/color/ColorConvertor.tsx`:
//! six boxes, one per format, and what typing into one, picking a colour and
//! the debounced conversion do to them. The conversion itself is
//! `logic-color`'s, the crate `main`'s wasm module is built from.

mod converter;
mod format;

pub use converter::{Converter, Typed};
pub use format::{Fields, Format};

#[cfg(test)]
mod tests;
