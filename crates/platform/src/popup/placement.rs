//! Where a popup goes: under its anchor, on the anchor's left edge, flipped
//! above it when the room below is too small, and shifted to stay on screen.
//! The maths is plain `f64`s, so the host tests it.

use super::Side;

/// A box in viewport pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Rect {
    pub(super) left: f64,
    pub(super) top: f64,
    pub(super) height: f64,
}

impl Rect {
    fn bottom(self) -> f64 {
        self.top + self.height
    }
}

/// The popup's top left corner, and the side of the anchor it opens on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Placement {
    pub(super) left: f64,
    pub(super) top: f64,
    pub(super) side: Side,
}

/// Below the anchor when it fits there, or when there is more room below than
/// above; otherwise above it. The corner is then pulled back inside the
/// viewport. A popup larger than the viewport sits at its top left.
pub(super) fn place(anchor: Rect, popup: (f64, f64), viewport: (f64, f64)) -> Placement {
    let (width, height) = popup;
    let (viewport_width, viewport_height) = viewport;
    let room_below = viewport_height - anchor.bottom();
    let side = if height <= room_below || room_below >= anchor.top {
        Side::Bottom
    } else {
        Side::Top
    };
    let top = match side {
        Side::Bottom => anchor.bottom(),
        Side::Top => anchor.top - height,
    };
    Placement {
        left: anchor.left.min(viewport_width - width).max(0.0),
        top: top.min(viewport_height - height).max(0.0),
        side,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const VIEWPORT: (f64, f64) = (1000.0, 800.0);

    fn anchor(left: f64, top: f64) -> Rect {
        Rect {
            left,
            top,
            height: 40.0,
        }
    }

    #[test]
    fn it_opens_below_the_anchor_on_its_left_edge() {
        let placed = place(anchor(100.0, 100.0), (200.0, 150.0), VIEWPORT);
        assert_eq!(
            placed,
            Placement {
                left: 100.0,
                top: 140.0,
                side: Side::Bottom
            }
        );
    }

    #[test]
    fn it_opens_below_when_it_just_fits() {
        let placed = place(anchor(0.0, 610.0), (200.0, 150.0), VIEWPORT);
        assert_eq!((placed.side, placed.top), (Side::Bottom, 650.0));
    }

    #[test]
    fn it_flips_above_when_below_is_too_small_and_above_is_larger() {
        let placed = place(anchor(100.0, 700.0), (200.0, 150.0), VIEWPORT);
        assert_eq!((placed.side, placed.top), (Side::Top, 550.0));
    }

    #[test]
    fn it_stays_below_when_neither_side_fits_and_below_is_larger() {
        // 100 below the anchor, 80 above it, and a popup of 300.
        let placed = place(anchor(100.0, 80.0), (200.0, 300.0), (1000.0, 220.0));
        assert_eq!(placed.side, Side::Bottom);
        // Pulled up so its bottom edge is the viewport's.
        assert_eq!(placed.top, 0.0);
    }

    #[test]
    fn it_shifts_left_to_stay_inside_the_right_edge() {
        let placed = place(anchor(900.0, 100.0), (200.0, 150.0), VIEWPORT);
        assert_eq!(placed.left, 800.0);
    }

    #[test]
    fn it_keeps_to_the_left_edge_of_a_viewport_narrower_than_it() {
        let placed = place(anchor(30.0, 100.0), (400.0, 150.0), (300.0, 800.0));
        assert_eq!(placed.left, 0.0);
    }

    #[test]
    fn an_anchor_off_the_left_edge_does_not_take_the_popup_with_it() {
        let placed = place(anchor(-50.0, 100.0), (200.0, 150.0), VIEWPORT);
        assert_eq!(placed.left, 0.0);
    }

    #[test]
    fn a_flip_above_never_goes_over_the_top_edge() {
        // 50 below the anchor, 710 above it, and a popup 750 tall.
        let placed = place(anchor(100.0, 710.0), (200.0, 750.0), VIEWPORT);
        assert_eq!(placed.side, Side::Top);
        assert_eq!(placed.top, 0.0);
    }
}
