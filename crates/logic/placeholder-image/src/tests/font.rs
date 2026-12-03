//! The font the text is drawn in on the canvas, `main`'s `autoSizeFont`, with a
//! text whose width is a fixed share of the size.

use super::*;

/// What the sizes asked about were, and the width each gave: a text of `units`
/// characters, each a `0.55` share of the size.
fn fit(width: u32, height: u32, units: f64) -> (f64, Vec<f64>) {
    let mut asked = Vec::new();
    let size = canvas_font_size::<()>(width, height, |size| {
        asked.push(size);
        Ok(units * size * 0.55)
    })
    .unwrap();
    (size, asked)
}

#[test]
fn a_font_is_written_as_main_writes_it() {
    assert_eq!(css_font(25.0), "bold 25px sans-serif");
    assert_eq!(css_font(18.75), "bold 18.75px sans-serif");
    assert_eq!(css_font(10.0), "bold 10px sans-serif");
}

#[test]
fn a_text_that_fits_takes_an_eighth_of_the_shorter_side() {
    assert_eq!(fit(800, 200, 7.0), (25.0, vec![25.0]));
    assert_eq!(fit(200, 800, 7.0), (25.0, vec![25.0]));
    assert_eq!(fit(150, 150, 7.0), (18.75, vec![18.75]));
}

#[test]
fn a_text_that_is_too_wide_is_measured_again_one_size_smaller_each_time() {
    // 200 wide: it may take 160. 15 units take 206 at 25, 82.5 at 10 (the probe),
    // and 156.75 at 19, the first size that fits.
    let (size, asked) = fit(200, 200, 15.0);
    assert!((size - 19.0).abs() < f64::EPSILON);
    assert_eq!(asked, [25.0, 10.0, 24.0, 23.0, 22.0, 21.0, 20.0, 19.0]);
    // 12 * 0.55 * 24 is 158.4, under 160, and 25 is 165.
    let (size, asked) = fit(200, 200, 12.0);
    assert_eq!((size, asked), (24.0, vec![25.0, 10.0, 24.0]));
}

/// A text that takes exactly the width it may is not shrunk.
#[test]
fn a_text_exactly_as_wide_as_it_may_be_is_kept() {
    // 100 wide: 80 is the most. 80 / 12.5 is 6.4 per size unit, so a measure of
    // exactly 80 at 12.5.
    let mut asked = 0;
    let size = canvas_font_size::<()>(100, 100, |_| {
        asked += 1;
        Ok(80.0)
    })
    .unwrap();
    assert_eq!((size, asked), (12.5, 1));
}

#[test]
fn the_font_is_never_below_ten_and_a_size_of_ten_is_not_shrunk() {
    // An eighth of 80 is 10: no smaller size is asked, whatever the width.
    let mut asked = 0;
    let size = canvas_font_size::<()>(80, 80, |_| {
        asked += 1;
        Ok(1e9)
    })
    .unwrap();
    assert_eq!((size, asked), (10.0, 1));
    // An eighth of 40 is 5, which is made 10 without asking again.
    let mut asked = 0;
    let size = canvas_font_size::<()>(40, 40, |_| {
        asked += 1;
        Ok(1e9)
    })
    .unwrap();
    assert_eq!((size, asked), (10.0, 1));
}

#[test]
fn what_the_canvas_cannot_measure_is_the_answer() {
    let first = canvas_font_size(200, 200, |_| Err::<f64, _>("no context"));
    assert_eq!(first, Err("no context"));
    // Too wide at 25, fits at the probe at 10, and is lost at the next size.
    let mut asked = 0;
    let later = canvas_font_size(200, 200, |_| {
        asked += 1;
        match asked {
            1 => Ok(1e9),
            2 => Ok(0.0),
            _ => Err("lost"),
        }
    });
    assert_eq!(later, Err("lost"));
    assert_eq!(asked, 3);
    // Lost at the probe.
    let mut asked = 0;
    let probed = canvas_font_size(200, 200, |_| {
        asked += 1;
        if asked == 1 { Ok(1e9) } else { Err("gone") }
    });
    assert_eq!(probed, Err("gone"));
}

/// A text too wide at the smallest size is measured at its first size and at
/// 10 only, and is made 10.
#[test]
fn a_text_too_wide_at_the_smallest_size_is_measured_twice() {
    // 200 wide: it may take 160. 400 units take 5 500 at 25, and 2 200 at 10.
    let (size, asked) = fit(200, 200, 400.0);
    assert_eq!((size, asked), (10.0, vec![25.0, 10.0]));
    // Exactly the width it may take at 10 is not too wide: the sizes between are
    // measured, and the first that fits is kept.
    let mut asked = Vec::new();
    let Ok(size) = canvas_font_size::<std::convert::Infallible>(200, 200, |size| {
        asked.push(size);
        Ok(if size > 10.0 { 1e9 } else { 160.0 })
    });
    assert_eq!(size, 10.0);
    assert_eq!(asked.len(), 17, "25 down to 10, with the probe at 10 first");
    assert_eq!(asked[1], 10.0);
}
