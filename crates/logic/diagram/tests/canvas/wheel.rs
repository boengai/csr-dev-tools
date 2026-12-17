use logic_diagram::canvas::{DeltaMode, Wheel, WheelEffect, wheel_effect, zoom_factor};

fn down(y: f64, mode: DeltaMode) -> Wheel {
    Wheel {
        y,
        mode,
        ..Wheel::default()
    }
}

fn doubles(factor: f64, times: f64) {
    assert!((factor.log2() - times).abs() < 1e-9, "{factor} for {times}");
}

#[test]
fn the_wheel_zooms_by_a_power_of_two_in_its_own_unit() {
    doubles(zoom_factor(down(-100.0, DeltaMode::Pixel), false), 0.2);
    doubles(zoom_factor(down(100.0, DeltaMode::Pixel), true), -0.2);
    doubles(zoom_factor(down(-2.0, DeltaMode::Line), false), 0.1);
    doubles(zoom_factor(down(-2.0, DeltaMode::Page), false), 2.0);
}

#[test]
fn a_pinch_goes_ten_times_as_far_on_a_mac_only() {
    let pinch = Wheel {
        ctrl: true,
        ..down(-10.0, DeltaMode::Pixel)
    };
    doubles(zoom_factor(pinch, true), 0.2);
    doubles(zoom_factor(pinch, false), 0.02);
}

#[test]
fn without_space_the_wheel_zooms() {
    let wheel = down(-100.0, DeltaMode::Pixel);
    assert_eq!(
        wheel_effect(wheel, false, false),
        WheelEffect::Zoom(zoom_factor(wheel, false))
    );
}

const SCROLL: Wheel = Wheel {
    x: 6.0,
    y: 10.0,
    mode: DeltaMode::Pixel,
    ctrl: false,
    meta: false,
    shift: false,
};

#[test]
fn with_space_the_view_goes_half_as_far_as_the_wheel() {
    assert_eq!(
        wheel_effect(SCROLL, true, false),
        WheelEffect::Pan { x: -3.0, y: -5.0 }
    );
    let lines = Wheel {
        mode: DeltaMode::Line,
        ..SCROLL
    };
    assert_eq!(
        wheel_effect(lines, true, true),
        WheelEffect::Pan {
            x: -60.0,
            y: -100.0
        }
    );
}

#[test]
fn shift_turns_the_wheel_sideways_off_a_mac() {
    let shifted = Wheel {
        shift: true,
        ..SCROLL
    };
    assert_eq!(
        wheel_effect(shifted, true, false),
        WheelEffect::Pan { x: -5.0, y: 0.0 }
    );
    assert_eq!(
        wheel_effect(shifted, true, true),
        WheelEffect::Pan { x: -3.0, y: -5.0 }
    );
    let lines = Wheel {
        mode: DeltaMode::Line,
        ..shifted
    };
    assert_eq!(
        wheel_effect(lines, true, false),
        WheelEffect::Pan { x: -100.0, y: 0.0 }
    );
}

#[test]
fn space_does_not_pan_a_pinch_or_a_zoom_key() {
    let ctrl = Wheel {
        ctrl: true,
        ..SCROLL
    };
    let meta = Wheel {
        meta: true,
        ..SCROLL
    };
    for (wheel, mac) in [(ctrl, false), (ctrl, true), (meta, true)] {
        assert!(matches!(
            wheel_effect(wheel, true, mac),
            WheelEffect::Zoom(_)
        ));
    }
    assert!(matches!(
        wheel_effect(meta, true, false),
        WheelEffect::Pan { .. }
    ));
}
