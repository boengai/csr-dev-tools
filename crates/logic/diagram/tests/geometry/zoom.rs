//! The viewport transform and the zoom, against `pointToRendererPoint`,
//! `rendererPointToPoint`, `XYPanZoom` and d3-zoom as `XYPanZoom` configures it.

use logic_diagram::geometry::{MAX_ZOOM, MIN_ZOOM, Point, Size, Viewport, ZOOM_STEP};

use crate::corpus::corpus;

const fn view(v: [f64; 3]) -> Viewport {
    Viewport {
        x: v[0],
        y: v[1],
        zoom: v[2],
    }
}

fn assert_same(got: Viewport, main: [f64; 3], what: &str) {
    assert_eq!([got.x, got.y, got.zoom], main, "{what}");
}

#[test]
fn a_point_is_taken_between_the_screen_and_the_flow_as_xyflow_takes_it() {
    let rows = corpus().points;
    assert!(rows.len() >= 200);
    for row in rows {
        let at = Point {
            x: row.point.x,
            y: row.point.y,
        };
        let viewport = view(row.viewport);
        assert_eq!(
            viewport.to_flow(at),
            Point {
                x: row.flow.x,
                y: row.flow.y
            }
        );
        assert_eq!(
            viewport.to_screen(at),
            Point {
                x: row.screen.x,
                y: row.screen.y
            }
        );
    }
}

#[test]
fn the_zoom_is_what_xyflow_and_d3_zoom_answer_from_every_start() {
    let rows = corpus().zoom;
    assert!(rows.len() > 500);
    let mut about = 0;
    for row in rows {
        let from = view(row.from);
        let pane = Size {
            width: row.pane[0],
            height: row.pane[1],
        };
        let middle = Point {
            x: pane.width / 2.0,
            y: pane.height / 2.0,
        };
        let (around, centred) = row
            .around
            .map_or((middle, true), |p| (Point { x: p[0], y: p[1] }, false));
        about += usize::from(!centred);
        let got = if row.op == "by" {
            from.scale_by(row.value, around)
        } else {
            from.scale_to(row.value, around)
        };
        assert_same(
            got,
            row.to,
            &format!(
                "{} {} from {:?} about {:?}: {got:?} not {:?}",
                row.op, row.value, row.from, row.around, row.to
            ),
        );
        if centred && (row.value - ZOOM_STEP).abs() < f64::EPSILON {
            assert_same(from.zoom_in(pane), row.to, "zoom in");
        }
        if centred && (row.value - 1.0 / ZOOM_STEP).abs() < f64::EPSILON {
            assert_same(from.zoom_out(pane), row.to, "zoom out");
        }
    }
    assert!(about > 100);
}

#[test]
fn the_zoom_stays_between_half_and_twice() {
    let pane = Size {
        width: 800.0,
        height: 600.0,
    };
    let mut viewport = Viewport::default();
    for _ in 0..20 {
        viewport = viewport.zoom_in(pane);
    }
    assert_eq!(viewport.zoom, MAX_ZOOM);
    assert!(viewport.at_max_zoom() && !viewport.at_min_zoom());
    for _ in 0..40 {
        viewport = viewport.zoom_out(pane);
    }
    assert_eq!(viewport.zoom, MIN_ZOOM);
    assert!(viewport.at_min_zoom() && !viewport.at_max_zoom());
    assert_eq!(ZOOM_STEP, 1.2);
}

#[test]
fn the_point_a_zoom_is_about_stays_where_it_is() {
    let from = Viewport {
        x: 35.0,
        y: -20.0,
        zoom: 1.0,
    };
    let at = Point { x: 300.0, y: 200.0 };
    let under = from.to_flow(at);
    let zoomed = from.scale_by(1.5, at);
    assert!((zoomed.to_screen(under).x - at.x).abs() < 1e-9);
    assert!((zoomed.to_screen(under).y - at.y).abs() < 1e-9);
}
