//! The wheel over the canvas: it zooms, and pans while Space is held
//! (`createPanOnScrollHandler` and d3-zoom's `wheelDelta` as xyflow sets it).

/// What a wheel's distances are counted in (`WheelEvent.deltaMode`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DeltaMode {
    #[default]
    Pixel,
    Line,
    Page,
}

/// One wheel event.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Wheel {
    pub x: f64,
    pub y: f64,
    pub mode: DeltaMode,
    /// Held, or set by the browser for a trackpad pinch.
    pub ctrl: bool,
    pub meta: bool,
    pub shift: bool,
}

/// What a wheel event does to the view.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum WheelEffect {
    /// The zoom is multiplied by this, the point under the cursor held still.
    Zoom(f64),
    /// The view moves by this many pixels.
    Pan { x: f64, y: f64 },
}

/// Pixels to a line where the wheel pans.
const PAN_LINE: f64 = 20.0;
/// How far the view goes for the wheel's distance.
const PAN_SPEED: f64 = 0.5;

/// What the zoom is multiplied by: `2^(-deltaY * unit)`, ten times as far for a
/// pinch on a Mac.
#[must_use]
pub fn zoom_factor(wheel: Wheel, mac: bool) -> f64 {
    let unit = match wheel.mode {
        DeltaMode::Line => 0.05,
        DeltaMode::Page => 1.0,
        DeltaMode::Pixel => 0.002,
    };
    let pinch = if wheel.ctrl && mac { 10.0 } else { 1.0 };
    (-wheel.y * unit * pinch).exp2()
}

/// A wheel zooms. With Space held it pans, unless Ctrl is held, or the key that
/// zooms: Meta on a Mac, Ctrl elsewhere. Off a Mac, Shift turns the wheel
/// sideways.
#[must_use]
pub fn wheel_effect(wheel: Wheel, space_held: bool, mac: bool) -> WheelEffect {
    if !space_held || wheel.ctrl || (mac && wheel.meta) {
        return WheelEffect::Zoom(zoom_factor(wheel, mac));
    }
    let line = if wheel.mode == DeltaMode::Line {
        PAN_LINE
    } else {
        1.0
    };
    let (x, y) = if wheel.shift && !mac {
        (wheel.y * line, 0.0)
    } else {
        (wheel.x * line, wheel.y * line)
    };
    WheelEffect::Pan {
        x: -x * PAN_SPEED,
        y: -y * PAN_SPEED,
    }
}
