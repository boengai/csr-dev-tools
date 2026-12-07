//! The math label notice and the size of the PNG file.

use logic_mermaid_renderer::{PngSize, math_labels_notice, png_size};

fn size(attributes: &str) -> Option<(u32, u32)> {
    png_size(&format!("<svg {attributes}><g></g></svg>")).map(|size| (size.width, size.height))
}

#[test]
fn the_notice_counts_the_labels_left_out() {
    assert_eq!(math_labels_notice(0), None);
    assert_eq!(
        math_labels_notice(1).as_deref(),
        Some("A math label ($$…$$) can't be drawn, so it's left out of the diagram.")
    );
    assert_eq!(
        math_labels_notice(3).as_deref(),
        Some("3 math labels ($$…$$) can't be drawn, so they're left out of the diagram.")
    );
}

#[test]
fn plain_and_px_lengths_are_doubled() {
    assert_eq!(size("width=\"120\" height=\"80\""), Some((240, 160)));
    assert_eq!(
        size("width=\" 120.5px \" height=\"80.25px\""),
        Some((241, 160))
    );
    assert_eq!(
        size("width=\"10\" height=\"20\" viewBox=\"0 0 1 1\""),
        Some((20, 40))
    );
}

#[test]
fn a_relative_length_gives_way_to_the_view_box() {
    // Journey says `width="100%"` beside a px height.
    assert_eq!(
        size("width=\"100%\" height=\"80\" viewBox=\"0 0 300 150\""),
        Some((600, 300))
    );
    assert_eq!(
        size("aria-label=\"a &quot;b>\" viewBox=\"-8,-8, 12.7,40\""),
        Some((25, 80))
    );
}

#[test]
fn a_size_that_cannot_be_read_is_800_by_600() {
    for attributes in [
        "",
        "width=\"100%\" height=\"100%\"",
        "width=\"0\" height=\"80\"",
        "viewBox=\"0 0 300\"",
        "viewBox=\"0 0 x 4\"",
        "width=\".5\" height=\"4\"",
    ] {
        assert_eq!(size(attributes), Some((1600, 1200)), "{attributes}");
    }
}

#[test]
fn a_root_tag_that_closes_itself_has_the_fallback_size() {
    for svg in ["<svg/>", "<svg>"] {
        let size = png_size(svg).map(|size| (size.width, size.height));
        assert_eq!(size, Some((1600, 1200)), "{svg}");
    }
}

#[test]
fn any_space_may_stand_between_attributes() {
    let svg = "<svg\u{a0}width=\"10\"\u{a0}height=\"20\">";
    let size = png_size(svg).map(|size| (size.width, size.height));
    assert_eq!(size, Some((20, 40)));
}

#[test]
fn only_the_root_tag_counts_and_there_has_to_be_one() {
    let svg = "<svg><svg width=\"5\" height=\"5\"></svg></svg>";
    assert_eq!(
        png_size(svg),
        Some(PngSize {
            width: 1600,
            height: 1200
        })
    );
    assert_eq!(png_size("<p>no</p>"), None);
    assert_eq!(png_size("<svgfoo>"), None);
}
