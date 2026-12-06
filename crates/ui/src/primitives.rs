//! The primitives we write ourselves (ADR-0034 §1).

pub mod checkbox;
pub mod crop_box;
pub mod dialog;
mod modal_frame;
pub mod radio;
pub mod select;
pub mod slider;
pub mod tabs;
pub mod toast;
#[cfg(test)]
pub(crate) use modal_frame::stand_in;
