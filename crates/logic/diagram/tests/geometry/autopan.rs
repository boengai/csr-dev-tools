//! `calcAutoPan`, and what the step is: a function of the pointer.

use logic_diagram::geometry::{
    AUTO_PAN_BAND, AUTO_PAN_SPEED, Point, Size, auto_pan_step, calc_auto_pan,
};

use crate::corpus::corpus;

fn pane(size: [f64; 2]) -> Size {
    Size {
        width: size[0],
        height: size[1],
    }
}

fn pointer(at: [f64; 2]) -> Point {
    Point { x: at[0], y: at[1] }
}

#[test]
fn the_step_is_what_calc_auto_pan_says_over_every_edge_of_every_pane() {
    let rows = corpus().autopan;
    assert!(rows.len() > 4000);
    let mut own = 0;
    for row in rows {
        let at = pointer(row.pointer);
        let got = calc_auto_pan(at, pane(row.pane), row.speed, row.distance);
        assert_eq!(
            [got.0, got.1],
            row.step,
            "{:?} in {:?}, speed {} and band {}",
            row.pointer,
            row.pane,
            row.speed,
            row.distance
        );
        if row.speed.to_bits() == AUTO_PAN_SPEED.to_bits()
            && row.distance.to_bits() == AUTO_PAN_BAND.to_bits()
        {
            let (x, y) = auto_pan_step(at, pane(row.pane));
            assert_eq!([x, y], row.step, "{:?} in {:?}", row.pointer, row.pane);
            own += 1;
        }
    }
    assert!(own > 3000);
}

const PANE: Size = Size {
    width: 800.0,
    height: 600.0,
};

fn step(x: f64, y: f64) -> (f64, f64) {
    auto_pan_step(Point { x, y }, PANE)
}

#[test]
fn the_step_is_15_times_the_depth_over_40_on_each_axis() {
    // 40 px in is the edge of the band; 1 px in or less is the first depth.
    assert_eq!(step(400.0, 300.0), (0.0, 0.0));
    assert_eq!(step(40.0, 300.0), (0.0, 0.0));
    assert_eq!(step(39.0, 300.0), (0.375, 0.0));
    assert_eq!(step(20.0, 300.0), (7.5, 0.0));
    assert_eq!(step(0.0, 300.0), (15.0, 0.0));
    assert_eq!(step(400.0, 1.0), (0.0, (39.0 / 40.0) * 15.0));
}

#[test]
fn the_depth_is_clamped_from_one_to_forty() {
    assert_eq!(step(39.99, 300.0).0, 0.375);
    assert_eq!(step(-500.0, 300.0).0, 15.0);
    assert_eq!(step(400.0, -1.0).1, 15.0);
}

#[test]
fn the_far_edge_pans_the_other_way_and_outside_the_band_it_is_zero() {
    assert_eq!(step(760.0, 300.0), (0.0, 0.0));
    assert_eq!(step(761.0, 300.0), (-0.375, 0.0));
    assert_eq!(step(800.0, 560.5).0, -15.0);
    assert_eq!(step(400.0, 599.0).1, -(39.0 / 40.0) * 15.0);
    assert_eq!(step(400.0, 560.0), (0.0, 0.0));
}

#[test]
fn the_step_of_a_pointer_does_not_depend_on_the_ones_before() {
    // No state, no timer: the same pointer gives the same step, in any order.
    let pointers = [(10.0, 10.0), (790.0, 590.0), (400.0, 300.0), (10.0, 10.0)];
    let first: Vec<_> = pointers.iter().map(|&(x, y)| step(x, y)).collect();
    let reversed: Vec<_> = pointers.iter().rev().map(|&(x, y)| step(x, y)).collect();
    assert_eq!(first.first(), first.last());
    assert_eq!(first.iter().rev().copied().collect::<Vec<_>>(), reversed);
}
