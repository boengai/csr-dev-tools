//! The arithmetic of the DB Diagram canvas (#220), as `@xyflow/system` 0.0.83
//! does it: the viewport transform, zoom, handle positions, the corners of an
//! edge path and the auto-pan step. Pure numbers: no browser crate, no timers.
//! The canvas measures, and calls these. Each is held to the real function of
//! xyflow by `tests/geometry`.

mod autopan;
mod bend;
mod handles;
mod number;
mod types;
mod zoom;

pub use autopan::{AUTO_PAN_BAND, AUTO_PAN_SPEED, auto_pan_step, calc_auto_pan};
pub use bend::corner_path;
pub use handles::{HandleBox, handle_position, measure_handle};
pub use number::js_number;
pub use types::{Point, Rect, Side, Size, Viewport};
pub use zoom::{MAX_ZOOM, MIN_ZOOM, ZOOM_STEP};
