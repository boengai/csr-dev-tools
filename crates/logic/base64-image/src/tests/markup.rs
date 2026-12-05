//! SVG: the documents a browser loads and the ones it does not.

use super::*;

const NS: &str = "xmlns='http://www.w3.org/2000/svg'";

fn document(text: &str) -> Option<(u32, u32)> {
    dimensions(text.as_bytes(), true)
}

#[test]
fn a_document_must_be_well_formed_xml_with_an_svg_root() {
    let s = "xmlns='http://www.w3.org/2000/svg' width='5' height='6'";
    for ok in [
        format!("<svg {s}/>"),
        format!("<svg  {s}/>"),
        format!("<svg\n\n{s}/>"),
        format!("<svg {s}></svg>"),
        format!("<?xml version='1.0'?><svg {s}/>"),
        format!("\u{feff}<svg {s}/>"),
        format!("  \n\t<svg {s}/>  \n"),
        format!("<!-- a --><svg {s}/><!-- b --><?p q?>"),
        format!("<svg {s} a=\"x\" b='y'/>"),
        format!("<svg {s} ><g/><g></g></svg >"),
        format!("<svg {s}><style><![CDATA[a>b]]></style></svg>"),
        format!("<svg {s}>&lt;&gt;&amp;&apos;&quot;&#65;&#x41;</svg>"),
        "<svg:svg xmlns:svg='http://www.w3.org/2000/svg' width='5' height='6'/>".to_owned(),
        format!("<svg {s} xmlns:x='http://www.w3.org/1999/xlink'><use x:href='#a'/></svg>"),
        format!("<svg {s} xml:space='preserve'/>"),
        format!("<svg {s}><a1-b.c_d/></svg>"),
        format!("<svg {s}>\u{1f600}</svg>"),
        format!("<svg {s}><?xy?><?x y?></svg>"),
        format!("<svg {s}><x:y xmlns:x='u'><x:z/></x:y></svg>"),
        format!("<!DOCTYPE svg><svg {s}/>"),
        format!("<!DOCTYPE svg PUBLIC \"-//W3C//DTD SVG 1.1//EN\" \"x>y\"><svg {s}/>"),
        format!("<!DOCTYPE svg [<!ENTITY a \"]\">]><svg {s}>&a;</svg>"),
        format!("<!DOCTYPE svg [<!ENTITY % p 'x'><!ENTITY a 'b'>]><svg {s}>&a;</svg>"),
    ] {
        assert_eq!(document(&ok), Some((5, 6)), "{ok}");
    }
}

#[test]
fn a_document_that_is_not_is_not_loaded() {
    let s = "xmlns='http://www.w3.org/2000/svg' width='5' height='6'";
    for bad in [
        String::new(),
        format!("<?xml?><svg {s}/>"),
        format!("<svg {s}>"),
        format!("<svg {s}"),
        "<svg xmlns='http://www.w3.org/2000/svg' width='5".to_owned(),
        "</svg>".to_owned(),
        "<svg xmlns='http://www.w3.org/2000/svg'><g></svg>".to_owned(),
        format!("<svg {s}></g>"),
        format!("<svg {s}></svg a='1'>"),
        "<svg xmlns='http://www.w3.org/2000/svg' width=5/>".to_owned(),
        format!("<svg {s} width='7'/>"),
        "<svg xmlns='http://www.w3.org/2000/svg'width='5'/>".to_owned(),
        "<svg xmlns='http://www.w3.org/2000/svg' hidden/>".to_owned(),
        format!("<svg {s} a='<'/>"),
        format!("<svg {s}><></svg>"),
        format!("<svg {s}>&nbsp;</svg>"),
        format!("<svg {s}>a & b</svg>"),
        format!("<svg {s}>&amp</svg>"),
        format!("<svg {s}>&#0;</svg>"),
        format!("<svg {s}>&#x110000;</svg>"),
        format!("<svg {s}>&#xD800;</svg>"),
        format!("<svg {s}>&#x1;</svg>"),
        format!("<svg {s}>&#+65;</svg>"),
        format!("<svg {s}>&#;</svg>"),
        format!("<svg {s}>&#x;</svg>"),
        format!("<svg {s} a='&bogus;'/>"),
        format!("<!DOCTYPE svg [<!ENTITY a 'b'>]><svg {s}>&c;</svg>"),
        format!("<!DOCTYPE svg><!DOCTYPE svg><svg {s}/>"),
        format!("<svg {s}/><!DOCTYPE svg>"),
        format!("<svg {s}><!-- a -- b --></svg>"),
        format!("<svg {s}><!-- a ---></svg>"),
        format!("<svg {s}><?xml a?></svg>"),
        format!("<svg {s}><![CDATA[a</svg>"),
        format!("<svg {s}>]]></svg>"),
        format!(" <?xml version='1.0'?><svg {s}/>"),
        format!("<?xml version='1.0'?><?xml version='1.0'?><svg {s}/>"),
        format!("<!-- a --><?xml version='1.0'?><svg {s}/>"),
        format!("<svg {s}/> x"),
        format!("<svg {s}/><g/>"),
        format!("<svg {s}/><svg {s}/>"),
        format!("x<svg {s}/>"),
        format!("<svg {s}>\0</svg>"),
        format!("<svg {s}>\u{1}</svg>"),
        format!("<svg {s}>\u{fffe}</svg>"),
        format!("<svg {s}\u{c}/>"),
        "<svg:svg xmlns='http://www.w3.org/2000/svg'/>".to_owned(),
        "<svg xmlns='http://example.com'/>".to_owned(),
        "<svg/>".to_owned(),
        "<html xmlns='http://www.w3.org/1999/xhtml'/>".to_owned(),
        format!("<SVG {s}/>"),
        format!("<x:svg {s}/>"),
        format!("<svg {s}><x:y/></svg>"),
        format!("<svg {s} x:a='1'/>"),
        format!("<svg {s}><x:y xmlns:x='u'/><x:z/></svg>"),
        format!("<svg {s}><1a/></svg>"),
        format!("<svg {s}><:a/></svg>"),
        format!("<svg {s} xmlns:a='u'><a:b:c/></svg>"),
        format!("<svg {s} xmlns:a='u'><a:/></svg>"),
        format!("<svg {s}><a b='1'c='2'/></svg>"),
        format!("<svg {s}><a b/></svg>"),
        format!("<svg {s}><a b=/></svg>"),
    ] {
        assert_eq!(document(&bad), None, "{bad}");
    }
}

#[test]
fn utf_16_with_a_byte_order_mark_is_read_and_other_encodings_are_not() {
    let text = "<svg xmlns='http://www.w3.org/2000/svg' width='5' height='6'/>";
    let units: Vec<u16> = std::iter::once(0xfeff).chain(text.encode_utf16()).collect();
    let little: Vec<u8> = [0xff, 0xfe]
        .into_iter()
        .chain(units[1..].iter().flat_map(|unit| unit.to_le_bytes()))
        .collect();
    let big: Vec<u8> = [0xfe, 0xff]
        .into_iter()
        .chain(units[1..].iter().flat_map(|unit| unit.to_be_bytes()))
        .collect();
    assert_eq!(dimensions(&little, true), Some((5, 6)));
    assert_eq!(dimensions(&big, true), Some((5, 6)));
    assert_eq!(dimensions(&little[..little.len() - 1], true), None);
    assert_eq!(
        dimensions(&[&[0xff, 0xfe][..], &[0x00, 0xd8]].concat(), true),
        None,
        "a lone surrogate"
    );
    assert_eq!(
        dimensions(&[text.as_bytes(), b"\xff"].concat(), true),
        None,
        "bytes that are not UTF-8"
    );
    assert_eq!(
        dimensions(
            &[b"<svg xmlns='http://www.w3.org/2000/svg'><title>\xe9</title></svg>"[..].to_vec()]
                .concat(),
            true
        ),
        None
    );
}

#[test]
fn elements_may_nest_as_deep_as_a_browser_reads() {
    let nested = |depth: usize| {
        format!(
            "<svg {NS} width='5' height='6'>{}{}</svg>",
            "<g>".repeat(depth),
            "</g>".repeat(depth)
        )
    };
    assert_eq!(document(&nested(4999)), Some((5, 6)));
    assert_eq!(document(&nested(5000)), None);
    assert_eq!(document(&nested(100_000)), None);
}

#[test]
fn a_prefix_is_in_scope_in_the_element_that_declares_it_and_below() {
    let a = "<svg xmlns='http://www.w3.org/2000/svg' width='5' height='6'";
    assert_eq!(
        document(&format!("{a} xmlns:x='u' x:a='1'><x:b/></svg>")),
        Some((5, 6))
    );
    assert_eq!(
        document(&format!("{a}><x:b xmlns:x='u'/></svg>")),
        Some((5, 6))
    );
    assert_eq!(
        document(&format!("{a}><c xmlns:x='u'><x:b/></c><x:d/></svg>")),
        None
    );
    assert_eq!(document(&format!("{a} xmlns:xmlns='u'/>")), Some((5, 6)));
}

#[test]
fn the_root_is_svg_by_its_local_name_in_the_svg_namespace() {
    let ns = "http://www.w3.org/2000/svg";
    assert_eq!(
        document(&format!(
            "<a:svg xmlns:a='{ns}' xmlns='x' width='3' height='4'/>"
        )),
        Some((3, 4))
    );
    assert_eq!(document(&format!("<a:g xmlns:a='{ns}'/>")), None);
    assert_eq!(
        document(&format!(
            "<svg xmlns='{ns}'><svg xmlns='x' width='9'/></svg>"
        )),
        Some((300, 150))
    );
}

#[test]
fn an_svg_type_is_what_makes_bytes_an_svg() {
    let svg = "<svg xmlns='http://www.w3.org/2000/svg' width='3' height='4'/>";
    for (head, loads) in [
        ("image/svg+xml", true),
        ("IMAGE/SVG+XML", true),
        ("image/svg+xml;charset=utf-8", true),
        ("image/svg+xml;utf8", true),
        (" image/svg+xml ", true),
        ("image/svg+xml\t", false),
        ("image/svg+xml\n", false),
        ("image/png", false),
        ("text/plain", false),
        ("", false),
        ("image/svg", false),
    ] {
        assert_eq!(
            base64_to_image_info(&format!("data:{head},{svg}")).is_some(),
            loads,
            "{head:?}"
        );
        assert_eq!(
            base64_to_image_info(&format!("data:{head};base64,{}", encode(svg.as_bytes())))
                .is_some(),
            loads,
            "{head:?} as Base64"
        );
    }
    assert_eq!(base64_to_image_info(&format!("data:image/png,{svg}")), None);
}

#[test]
fn a_data_uri_is_read_as_a_browser_reads_it() {
    let svg = "<svg xmlns='http://www.w3.org/2000/svg' width='1\n0' height='4'/>";
    // A line break stays in the text, where it makes the width no length.
    assert_eq!(info_of(&format!("data:image/svg+xml,{svg}")).width, 300);
    assert_eq!(
        info_of(&format!("data:image/svg+xml,{}", svg.replace('\n', "%0A"))).width,
        300
    );
    assert_eq!(
        info_of(
            "data:image/svg+xml,<svg xmlns='http://www.w3.org/2000/svg' width='%31%30' height='4'/>"
        )
        .width,
        10
    );
    assert_eq!(
        info_of(
            "data:image/svg+xml,<svg xmlns='http://www.w3.org/2000/svg' width='1%3' height='4'/>"
        )
        .width,
        300
    );
    // The URL ends at a `#`, and a `?` is in it.
    assert_eq!(
        info_of(
            "data:image/svg+xml,<svg xmlns='http://www.w3.org/2000/svg' width='3' height='4'/>#x"
        )
        .height,
        4
    );
    assert_eq!(
        base64_to_image_info("data:image/svg+xml,<svg xmlns='http://www.w3.org/2000/svg'/>?x=1"),
        None
    );
}
