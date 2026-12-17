//! The arithmetic of the DB Diagram canvas (#220), as `@xyflow/system` 0.0.83
//! does it: the viewport transform, zoom, fit-view, the smoothstep edge path,
//! handle positions, the `MiniMap`'s view box and the auto-pan step. Pure
//! numbers: no browser crate, no timers. The canvas measures, and calls these.
//! Each is held to the real function of xyflow by `tests/geometry`.

mod autopan;
mod bend;
mod fit;
mod handles;
mod minimap;
mod number;
mod path;
mod types;
mod zoom;

pub use autopan::{AUTO_PAN_BAND, AUTO_PAN_SPEED, auto_pan_step, calc_auto_pan};
pub use bend::corner_path;
pub use fit::{
    FIT_PADDING, TOOLBAR_FIT_PADDING, bounds_of_rects, fit_view, nodes_bounds, viewport_for_bounds,
};
pub use handles::{HandleBox, handle_position, measure_handle};
pub use minimap::{MINIMAP_HEIGHT, MINIMAP_OFFSET_SCALE, MINIMAP_WIDTH, MiniMap, minimap};
pub use number::js_number;
pub use path::{
    EDGE_HANDLE_HALF, SmoothStep, SmoothStepOptions, relationship_path, smooth_step_path,
};
pub use types::{Point, Rect, Side, Size, Viewport};
pub use zoom::{MAX_ZOOM, MIN_ZOOM, ZOOM_STEP};
