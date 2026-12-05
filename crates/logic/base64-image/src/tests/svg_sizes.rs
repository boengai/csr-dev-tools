//! SVG: the size of its root, and the documents a browser does not load.

use super::*;

const NS: &str = "xmlns='http://www.w3.org/2000/svg'";

fn svg_size(attributes: &str) -> Option<(u32, u32)> {
    dimensions(format!("<svg {NS} {attributes}/>").as_bytes(), true)
}

#[test]
fn a_size_is_the_roots_width_and_height_in_pixels() {
    for (attributes, size) in [
        ("width='10' height='20'", (10, 20)),
        ("width='10.4' height='10.5'", (10, 11)),
        ("width='.5' height='7.5'", (1, 8)),
        ("width='1e1' height='2E+1'", (10, 20)),
        ("width='+5' height='5'", (5, 5)),
        ("width=' 10 ' height=' 20 '", (10, 20)),
        ("width='12pt' height='6PT'", (16, 8)),
        ("width='1pc' height='1em'", (16, 16)),
        ("width='10mm' height='5mm'", (38, 19)),
        ("width='1cm' height='2cm'", (38, 76)),
        ("width='1in' height='2in'", (96, 192)),
        ("width='2ex' height='1ex'", (18, 9)),
        ("width='40q' height='40Q'", (38, 38)),
        ("width='10px' height='5PX'", (10, 5)),
        ("width='-5' height='5'", (0, 5)),
        ("width='0' height='0'", (0, 0)),
        ("width='1e12' height='1e999'", (33_554_428, 33_554_428)),
        ("width='10vw' height='5vh'", (0, 0)),
        ("width='1vmin' height='1vmax'", (0, 0)),
    ] {
        assert_eq!(svg_size(attributes), Some(size), "{attributes}");
    }
}

#[test]
fn a_length_that_is_none_is_auto() {
    for attributes in [
        "width='5.' height='5'",
        "width='auto' height='5'",
        "width='50%' height='5'",
        "width='10 px' height='5'",
        "width='10foo' height='5'",
        "width='--5' height='5'",
        "width='0x10' height='5'",
        "width='' height='5'",
        "width='e5' height='5'",
        "width='1e' height='5'",
    ] {
        assert_eq!(svg_size(attributes), Some((300, 5)), "{attributes}");
    }
    assert_eq!(
        svg_size("width='1e' height='5' width='9'"),
        None,
        "a repeated attribute"
    );
}

#[test]
fn what_is_missing_comes_from_the_view_box_and_the_default_box() {
    for (attributes, size) in [
        ("", (300, 150)),
        ("width='50'", (50, 150)),
        ("height='50'", (300, 50)),
        ("width='60' viewBox='0 0 30 40'", (60, 80)),
        ("height='60' viewBox='0 0 30 40'", (45, 60)),
        ("width='100' height='50' viewBox='0 0 30 40'", (100, 50)),
        ("viewBox='0 0 40 10'", (300, 75)),
        ("viewBox='0 0 10 10'", (150, 150)),
        ("viewBox='0 0 10 40'", (38, 150)),
        ("viewBox='0 0 30 40'", (113, 150)),
        ("viewBox='0 0 3 2'", (225, 150)),
        ("viewBox='0 0 2 1'", (300, 150)),
        ("viewBox='0,0,30,40'", (113, 150)),
        ("viewBox='  0   0 30    40 '", (113, 150)),
        ("viewBox='0 0 3e1 4e1'", (113, 150)),
        ("width='50%' height='50%' viewBox='0 0 30 40'", (113, 150)),
        ("viewBox='0 0 30'", (300, 150)),
        ("viewBox='0 0 30 40 50'", (300, 150)),
        ("viewBox='0 0 0 40'", (300, 150)),
        ("viewBox='0 0 30 0'", (300, 150)),
        ("viewBox='0 0 -3 40'", (300, 150)),
        ("viewBox='a b c d'", (300, 150)),
        ("Width='20' width='10'", (10, 150)),
    ] {
        assert_eq!(svg_size(attributes), Some(size), "{attributes}");
    }
}
