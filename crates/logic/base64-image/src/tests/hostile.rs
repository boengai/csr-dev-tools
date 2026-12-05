//! Input that is made to hurt: it fails closed, or loads, and never panics,
//! hangs or allocates what a header claims.

use super::samples::{sample_tiff, size_of as measured};
use super::*;

#[test]
fn no_cut_of_any_image_panics() {
    let svg = b"<?xml version=\"1.0\"?><!DOCTYPE svg [<!ENTITY a \"b\">]><svg xmlns=\"http://www.w3.org/2000/svg\" width=\"3\"><g a='1'>&a;<!-- c --><![CDATA[x]]><?p q?></g></svg>";
    let mut images = vec![(sample_png(3, 2), false), (svg.to_vec(), true)];
    images.push((super::samples::jpeg_with_exif(), false));
    for (bytes, is_svg) in images {
        for cut in 0..=bytes.len() {
            let _ = dimensions(&bytes[..cut], is_svg);
        }
        // And each byte made every other value in turn.
        for at in 0..bytes.len() {
            for value in [0, 1, 0x7f, 0x80, 0xff] {
                let mut changed = bytes.clone();
                changed[at] = value;
                let _ = dimensions(&changed, is_svg);
            }
        }
    }
}

#[test]
fn a_header_that_claims_a_huge_image_is_read_without_making_it() {
    for (width, height) in [
        (u32::MAX, u32::MAX),
        (0x7fff_ffff, 0x7fff_ffff),
        (1_000_000, 1_000_000),
    ] {
        let text = encode(&sample_png(width, height));
        assert_eq!(base64_to_image_info(&text), None);
    }
    let huge = "<svg xmlns='http://www.w3.org/2000/svg' width='1e308' height='1e308'/>";
    let found = info_of(&format!("data:image/svg+xml,{huge}"));
    assert_eq!((found.width, found.height), (33_554_428, 33_554_428));
}

#[test]
fn a_length_that_runs_past_the_data_is_not_followed() {
    let long = sample_chunk("tEXt", b"x");
    let mut png = sample_png(3, 2)[..33].to_vec();
    png.extend(&long);
    png[33..37].copy_from_slice(&u32::MAX.to_be_bytes());
    assert_eq!(dimensions(&png, false), None);
    let mut gif = b"GIF89a\x01\0\x01\0\0\0\0".to_vec();
    gif.extend([0x21, 0xff, 255]);
    assert_eq!(dimensions(&gif, false), None);
    let mut webp = b"RIFF\xff\xff\xff\xffWEBPVP8X\xff\xff\xff\xff".to_vec();
    webp.extend([0; 10]);
    assert_eq!(dimensions(&webp, false), None);
}

#[test]
fn text_that_is_not_an_image_never_loads() {
    for text in [
        "",
        " ",
        "data:",
        "data:,",
        "data:;base64,",
        "data:image/png;base64,!!!",
        "data:image/png;base64,A",
        "data:image/png;base64,AAAAA",
        "%",
        "%%%",
        "data:image/png,%",
        "data:image/png;base64,%4",
        "\0",
        "\u{1f600}",
        "javascript:alert(1)",
        "<svg/>",
        "<script>alert(1)</script>",
        "data:text/html;base64,PHNjcmlwdD4=",
        "data:image/svg+xml,<script>alert(1)</script>",
    ] {
        assert_eq!(base64_to_image_info(text), None, "{text:?}");
    }
}

#[test]
fn a_script_in_an_svg_is_no_markup_of_the_page() {
    // The image is the data URI as typed, for an `<img>`, which runs no script;
    // nothing of it is made into markup here.
    let svg = "<svg xmlns='http://www.w3.org/2000/svg' width='5' height='6' onload='alert(1)'><script>alert(1)</script></svg>";
    let found = info_of(&format!("data:image/svg+xml,{svg}"));
    assert_eq!(found.data_uri, format!("data:image/svg+xml,{svg}"));
    assert!(!found.caption().contains('<'));
    assert_eq!(found.filename(), "image.unknown");
}

#[test]
fn a_format_name_with_markup_is_text_in_the_caption_and_the_file_name() {
    let name = "x\"><img src=x onerror=alert(1)>";
    let uri = sample_uri(&format!("image/{name}"), &sample_png(3, 2));
    let found = info_of(&uri);
    assert_eq!(found.format, name);
    assert!(found.caption().contains("<IMG SRC=X ONERROR=ALERT(1)>"));
    assert_eq!(found.filename(), format!("image.{name}"));
}

#[test]
fn text_with_many_percent_signs_and_blanks_is_read_in_linear_time() {
    let text = format!("data:image/png;base64,{}", "% ".repeat(200_000));
    assert_eq!(base64_to_image_info(&text), None);
    let deep = format!(
        "data:image/svg+xml,<svg xmlns='http://www.w3.org/2000/svg'>{}",
        "<g>".repeat(400_000)
    );
    assert_eq!(base64_to_image_info(&deep), None);
    let attributes = format!(
        "<svg xmlns='http://www.w3.org/2000/svg' {}/>",
        (0..3000)
            .map(|n| format!("a{n}='1'"))
            .collect::<Vec<_>>()
            .join(" ")
    );
    assert!(base64_to_image_info(&format!("data:image/svg+xml,{attributes}")).is_some());
}

/// `piece(0)` to `piece(count - 1)`, one after the other.
fn each(count: usize, piece: impl Fn(usize) -> String) -> String {
    (0..count).map(piece).collect()
}

/// An SVG data URI of `root`'s attributes and `inner`, with a doctype before it.
fn plain_svg(doctype: &str, attributes: &str, inner: &str) -> String {
    format!(
        "data:image/svg+xml,{doctype}<svg xmlns='http://www.w3.org/2000/svg' \
         width='5' height='6' {attributes}>{inner}</svg>"
    )
}

#[test]
fn a_tag_of_very_many_attributes_is_read_in_linear_time() {
    // An empty root, so no content is read: a reader that stalls there would
    // take the whole tag again for every byte of it.
    let svg = |attributes: &str| {
        format!(
            "data:image/svg+xml,<svg xmlns='http://www.w3.org/2000/svg' \
             width='5' height='6' {attributes}/>"
        )
    };
    let attributes: String = each(100_000, |n| format!("a{n}='1' "));
    let found = base64_to_image_info(&svg(&attributes));
    assert_eq!(found.map(|found| (found.width, found.height)), Some((5, 6)));
    let repeated = format!("{attributes}a99999='2'");
    assert_eq!(base64_to_image_info(&svg(&repeated)), None);
}

#[test]
fn very_many_entities_and_references_are_read_in_linear_time() {
    let declared: String = each(40_000, |n| format!("<!ENTITY e{n} 'x'>"));
    let used: String = each(40_000, |n| format!("&e{n};"));
    let doctype = format!("<!DOCTYPE svg [{declared}]>");
    let found = base64_to_image_info(&plain_svg(&doctype, "", &used));
    assert_eq!(found.map(|found| (found.width, found.height)), Some((5, 6)));
    let undeclared = format!("{used}&e40000;");
    assert_eq!(
        base64_to_image_info(&plain_svg(&doctype, "", &undeclared)),
        None
    );
}

#[test]
fn many_prefixes_in_scope_are_looked_up_in_one_step() {
    let opened: String = each(4000, |n| format!("<g xmlns:p{n}='u{n}'>"));
    let closed = "</g>".repeat(4000);
    let siblings = "<p0:a/><p3999:a/>".repeat(2000);
    let found = base64_to_image_info(&plain_svg("", "", &format!("{opened}{siblings}{closed}")));
    assert_eq!(found.map(|found| (found.width, found.height)), Some((5, 6)));
    let unbound = format!("{opened}{siblings}<p4000:a/>{closed}");
    assert_eq!(base64_to_image_info(&plain_svg("", "", &unbound)), None);
}

#[test]
fn a_prefix_goes_out_of_scope_with_its_element() {
    let inner = "<g xmlns:p='u'><p:a/></g><g xmlns:p='v'><p:a/></g>";
    assert!(base64_to_image_info(&plain_svg("", "", inner)).is_some());
    let after = "<g xmlns:p='u'/><p:a/>";
    assert_eq!(base64_to_image_info(&plain_svg("", "", after)), None);
    let shadowed = "<g xmlns:p='u'><g xmlns:p='v'/><p:a/></g>";
    assert!(base64_to_image_info(&plain_svg("", "", shadowed)).is_some());
}

#[test]
fn many_exif_blocks_that_overstate_their_entries_are_read_in_linear_time() {
    // Each block says 65535 entries and holds one, so a reader that counts
    // what it says would do 65535 steps for each of 50,000 blocks.
    let mut tiff = sample_tiff(true, 1);
    tiff[8..10].copy_from_slice(&u16::MAX.to_be_bytes());
    tiff[10..12].copy_from_slice(&0x0100_u16.to_be_bytes());
    let chunk = sample_chunk("eXIf", &tiff);
    let png = sample_png(7, 5);
    let blocks = chunk.repeat(50_000);
    let with = [&png[..33], &blocks[..], &png[33..]].concat();
    assert_eq!(measured(&with), Some((7, 5)));
    let turned = [
        &png[..33],
        &blocks[..],
        &sample_chunk("eXIf", &sample_tiff(true, 6)),
        &png[33..],
    ]
    .concat();
    assert_eq!(measured(&turned), Some((5, 7)));
}
