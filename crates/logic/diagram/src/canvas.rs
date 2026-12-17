//! What the canvas does with its input (ADR-0039 §1), as React Flow 12.12 does
//! it: the wheel, the key that pans, where the handles are and which one a
//! connection ends on, and the `MiniMap`'s drag. Pure numbers and states: the
//! canvas hears the browser and calls these. [`crate::geometry`] holds the
//! arithmetic under them.

mod gesture;
mod handles;
mod minimap;
mod pan_key;
mod wheel;

pub use gesture::{dragged_to, past_drag_threshold};
pub use handles::{
    CONNECTION_RADIUS, Handle, HandleId, NodeSize, closest_handle, connection, connection_path,
    handle_center, handle_edge, handles_of, side_of,
};
pub use minimap::{minimap_drag, minimap_mask};
pub use pan_key::{PanKey, PressedIn};
pub use wheel::{DeltaMode, Wheel, WheelEffect, wheel_effect, zoom_factor};
