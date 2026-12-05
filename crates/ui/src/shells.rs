//! The layout shells (ADR-0027, `docs/ux/README.md`). Each builds its Tool's
//! [`ToolView`](crate::entry::ToolView) with its own layout marker.

pub mod codec;
pub mod comparator;
pub mod file_processor;
pub mod generator;
pub(crate) mod local_store;
mod runs;
mod text_output;
pub mod transformer;
