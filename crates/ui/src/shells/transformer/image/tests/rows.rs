//! What the shell keeps of an image: its rows, and what compute runs to.

use super::*;
use crate::shells::transformer::{Compute, Image, ImageWithText, Kind};

/// The shell keeps every output as rows: one for each part, and none for
/// the empty state.
#[test]
fn an_image_is_kept_as_a_row_for_each_part_and_read_back() {
    let rows = image(Some("<svg/>")).into_rows();
    let view = ImageView::of(&rows).expect("an image");
    assert_eq!(
        (view.alt, view.filename, view.src, view.copy),
        ("QR Code", "qr-code.png", PNG, Some("<svg/>"))
    );
    assert_eq!(rows.len(), 4);
}

#[test]
fn an_image_with_no_text_form_has_no_copy_row() {
    let rows = image(None).into_rows();
    assert_eq!(rows.len(), 3);
    assert_eq!(ImageView::of(&rows).expect("an image").copy, None);
}

/// A blank source and an error leave no rows, and no rows are no image.
/// A text form given twice is the last one, so Copy has one thing to take.
#[test]
fn a_text_form_given_twice_is_the_last_one() {
    let rows = image(Some("<a/>")).with_copy("<b/>").into_rows();
    assert_eq!(rows.len(), 4);
    assert_eq!(ImageView::of(&rows).expect("an image").copy, Some("<b/>"));
}

#[test]
fn no_rows_are_no_image() {
    assert!(ImageView::of(&[]).is_none());
    let rows = image(None).into_rows();
    assert!(ImageView::of(&rows[..2]).is_none());
}

fn make(source: &str) -> Result<TransformerImage, String> {
    if source.contains('!') {
        return Err("cannot render".to_owned());
    }
    Ok(TransformerImage::new(source, "qr-code.png", PNG))
}

#[test]
fn compute_runs_to_the_rows_of_the_image_and_a_blank_source_to_none() {
    let compute = Image::compute(make);
    assert!(matches!(compute, Compute::Image(_)));
    let rows = compute.run("hello", "", "").expect("rows");
    assert_eq!(ImageView::of(&rows).expect("an image").alt, "hello");
    assert!(compute.run("  \n", "", "").expect("rows").is_empty());
}

#[test]
fn an_error_of_compute_is_the_error_and_leaves_no_rows() {
    assert_eq!(
        Image::compute(make).run("a!", "", "").unwrap_err(),
        "cannot render"
    );
}

#[test]
fn both_image_kinds_run_the_same_compute() {
    assert!(Image::compute(make) == ImageWithText::<Svg>::compute(make));
    assert!(Image::compute(make) != Compute::Text(|_| Ok(String::new())));
}
