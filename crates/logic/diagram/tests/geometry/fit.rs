//! Fit view, against `getViewportForBounds` and `fitViewport`.

use logic_diagram::geometry::{
    FIT_PADDING, Rect, Size, TOOLBAR_FIT_PADDING, bounds_of_rects, fit_view, nodes_bounds,
    viewport_for_bounds,
};

use crate::corpus::corpus;

const fn pane(size: [f64; 2]) -> Size {
    Size {
        width: size[0],
        height: size[1],
    }
}

#[test]
fn the_viewport_for_bounds_is_what_xyflow_answers() {
    let rows = corpus().bounds;
    assert!(rows.len() >= 200);
    for row in rows {
        let got = viewport_for_bounds(row.rect.get(), pane(row.pane), row.padding);
        assert_eq!(
            [got.x, got.y, got.zoom],
            row.viewport,
            "{:?} padding {}",
            row.pane,
            row.padding
        );
    }
}

#[test]
fn fit_view_is_what_fit_viewport_does_to_the_measured_nodes() {
    let rows = corpus().fit;
    assert!(rows.len() >= 150);
    let (mut empty, mut fitted) = (0, 0);
    for row in rows {
        let nodes: Vec<Rect> = row.nodes.iter().map(crate::corpus::Rect::get).collect();
        let got = fit_view(&nodes, pane(row.pane), row.padding).map(|v| [v.x, v.y, v.zoom]);
        assert_eq!(got, row.viewport, "{} nodes in {:?}", nodes.len(), row.pane);
        empty += usize::from(got.is_none());
        fitted += usize::from(got.is_some());
    }
    assert!(empty > 5 && fitted > 100);
}

/// `fitViewport` of the library, run on a far node of each size below with a
/// good one at the origin: `[540, 310, 2]` every time.
#[test]
fn a_node_whose_size_is_nothing_or_not_a_number_is_not_counted() {
    let good = Rect {
        x: 0.0,
        y: 0.0,
        width: 100.0,
        height: 50.0,
    };
    let alone = fit_view(&[good], pane([1280.0, 720.0]), FIT_PADDING);
    assert_eq!(alone.map(|v| [v.x, v.y, v.zoom]), Some([540.0, 310.0, 2.0]));
    for (width, height) in [
        (f64::NAN, 40.0),
        (40.0, f64::NAN),
        (0.0, 40.0),
        (40.0, 0.0),
        (-0.0, 40.0),
    ] {
        let far = Rect {
            x: 5000.0,
            y: 5000.0,
            width,
            height,
        };
        let got = fit_view(&[good, far], pane([1280.0, 720.0]), FIT_PADDING);
        assert_eq!(got, alone, "a far node of {width} by {height}");
    }
}

#[test]
fn the_paddings_are_the_mount_s_and_the_toolbar_s() {
    assert_eq!(FIT_PADDING, 0.1);
    assert_eq!(TOOLBAR_FIT_PADDING, 0.2);
}

#[test]
fn bounds_hold_every_rectangle_and_none_is_the_origin() {
    let a = Rect {
        x: 10.0,
        y: 20.0,
        width: 30.0,
        height: 40.0,
    };
    let b = Rect {
        x: -5.0,
        y: 50.0,
        width: 10.0,
        height: 100.0,
    };
    let both = Rect {
        x: -5.0,
        y: 20.0,
        width: 45.0,
        height: 130.0,
    };
    assert_eq!(bounds_of_rects(a, b), both);
    assert_eq!(nodes_bounds(&[a, b]), both);
    assert_eq!(nodes_bounds(&[a]), a);
    assert_eq!(nodes_bounds(&[]), Rect::default());
}

#[test]
fn a_zoom_that_is_not_a_number_stays_one_whichever_side_it_comes_from() {
    // Math.min of 0 / 0 and anything is NaN; Rust's `f64::min` would answer the other.
    let bounds = |width: f64, height: f64| Rect {
        x: 0.0,
        y: 0.0,
        width,
        height,
    };
    let size = |width: f64, height: f64| Size { width, height };
    let across = viewport_for_bounds(bounds(0.0, 50.0), size(0.0, 100.0), 0.0);
    assert!(across.zoom.is_nan());
    let down = viewport_for_bounds(bounds(50.0, 0.0), size(100.0, 0.0), 0.0);
    assert!(down.zoom.is_nan());
}
