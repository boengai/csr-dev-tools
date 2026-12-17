//! What `main`'s Tool does with its boxes before it draws: the size, the two
//! colours and the words it shows for each box it refuses.

use super::*;

fn boxes<'a>(width: &'a str, height: &'a str) -> Fields<'a> {
    Fields {
        width,
        height,
        bg_color: "#cccccc",
        text: "",
        text_color: "#666666",
    }
}

fn size_of(width: &str, height: &str) -> Result<(u32, u32), String> {
    placeholder(boxes(width, height)).map(|made| (made.width, made.height))
}

const BAD_SIZE: &str = "Enter valid dimensions (e.g., 800 x 600)";
const TOO_BIG: &str = "Maximum dimension is 4096x4096";

#[test]
fn the_default_boxes_make_the_default_image() {
    assert_eq!(placeholder(boxes("800", "600")), Ok(default_options()));
}

#[test]
fn the_text_and_the_colours_are_kept_as_given() {
    let made = placeholder(Fields {
        width: "10",
        height: "20",
        bg_color: "#abc",
        text: "  Hi  ",
        text_color: "#A1B2C3",
    })
    .unwrap();
    assert_eq!(
        made,
        Placeholder {
            width: 10,
            height: 20,
            bg_color: "#abc".to_owned(),
            text_color: "#A1B2C3".to_owned(),
            text: "  Hi  ".to_owned(),
        }
    );
}

/// `Number(text)`, rounded with `Math.round`.
#[test]
fn a_side_is_a_number_as_javascript_reads_it_and_rounded() {
    assert_eq!(size_of(" 800 ", "\t600\n"), Ok((800, 600)));
    assert_eq!(size_of("0x20", "0b101"), Ok((32, 5)));
    assert_eq!(size_of("1e2", "+7"), Ok((100, 7)));
    assert_eq!(size_of("4096.4", "0.5"), Ok((4096, 1)));
    assert_eq!(size_of("2.5", "3.5"), Ok((3, 4)));
    assert_eq!(size_of("\u{FEFF}5\u{A0}", "1"), Ok((5, 1)));
    assert_eq!(size_of("4096", "4096"), Ok((4096, 4096)));
    assert_eq!(size_of("1", "1"), Ok((1, 1)));
}

#[test]
fn a_side_that_is_not_a_positive_finite_number_is_refused() {
    for bad in [
        "",
        "   ",
        "\u{FEFF}",
        "abc",
        "wide",
        "1_000",
        "0.4",
        "0",
        "-1",
        "-0.4",
        "Infinity",
        "-Infinity",
        "NaN",
        "1e999",
        "12px",
        "٣",
        "0x",
        "-0x10",
        "1,5",
    ] {
        assert_eq!(
            size_of(bad, "600"),
            Err(BAD_SIZE.to_owned()),
            "width {bad:?}"
        );
        assert_eq!(
            size_of("800", bad),
            Err(BAD_SIZE.to_owned()),
            "height {bad:?}"
        );
    }
}

#[test]
fn a_side_past_the_limit_names_the_limit() {
    for big in ["4097", "5000", "4096.5", "1e5", "1e300"] {
        assert_eq!(size_of(big, "600"), Err(TOO_BIG.to_owned()), "width {big}");
        assert_eq!(size_of("800", big), Err(TOO_BIG.to_owned()), "height {big}");
    }
}

/// `main` checks that both are numbers before it checks the limit.
#[test]
fn a_side_that_is_wrong_is_reported_before_one_that_is_too_big() {
    assert_eq!(size_of("5000", "abc"), Err(BAD_SIZE.to_owned()));
    assert_eq!(size_of("abc", "5000"), Err(BAD_SIZE.to_owned()));
    assert_eq!(size_of("5000", "0"), Err(BAD_SIZE.to_owned()));
    assert_eq!(size_of("0", "5000"), Err(BAD_SIZE.to_owned()));
    assert_eq!(size_of("5000", "5000"), Err(TOO_BIG.to_owned()));
}

#[test]
fn a_colour_that_is_not_hex_is_refused_after_the_size() {
    let fields = |bg_color, text_color| Fields {
        bg_color,
        text_color,
        ..boxes("800", "600")
    };
    assert_eq!(
        placeholder(fields("red", "#666666")),
        Err("Pick a valid background color".to_owned())
    );
    assert_eq!(
        placeholder(fields("#cccccc", "#66666")),
        Err("Pick a valid text color".to_owned())
    );
    assert_eq!(
        placeholder(fields("", "")),
        Err("Pick a valid background color".to_owned())
    );
    let bad_everything = Fields {
        bg_color: "red",
        text_color: "blue",
        ..boxes("5000", "600")
    };
    assert_eq!(placeholder(bad_everything), Err(TOO_BIG.to_owned()));
}

#[test]
fn hex_is_three_or_six_digits_after_a_hash() {
    for hex in ["#abc", "#ABC", "#aBc012", "#000000", "#FFFFFF", "#123"] {
        assert!(is_hex(hex), "{hex}");
    }
    for not in [
        "",
        "#",
        "abc",
        "#ab",
        "#abcd",
        "#abcde",
        "#abcdefa",
        "#abg",
        "#abcdeg",
        "##abc",
        "#abc ",
        " #abc",
        "#abc\n",
        "#ab\u{e9}",
        "red",
    ] {
        assert!(!is_hex(not), "{not:?}");
    }
}

#[test]
fn the_picker_is_given_six_digits_and_black_for_anything_else() {
    assert_eq!(picker_hex("#cccccc"), "#cccccc");
    assert_eq!(picker_hex("#A1B2C3"), "#A1B2C3");
    assert_eq!(picker_hex("#abc"), "#aabbcc");
    assert_eq!(picker_hex("#F0a"), "#FF00aa");
    assert_eq!(picker_hex("#abcd"), "#000000");
    assert_eq!(picker_hex("red"), "#000000");
    assert_eq!(picker_hex(""), "#000000");
}

#[test]
fn the_image_says_its_text_or_its_size() {
    let plain = default_options();
    assert_eq!(plain.display_text(), "800x600");
    let words = with(|o| o.text = "Hello".to_owned());
    assert_eq!(words.display_text(), "Hello");
    assert_eq!(plain.file_stem(), "placeholder-800x600");
    assert_eq!(
        plain.alt(),
        "Placeholder preview: 800x600, background #cccccc, text #666666"
    );
    assert_eq!(
        with(|o| {
            o.text = "Hello World".to_owned();
            o.bg_color = "#ff0000".to_owned();
        })
        .alt(),
        "Placeholder preview: Hello World, background #ff0000, text #666666"
    );
}

#[test]
fn the_default_svg_is_what_main_builds() {
    assert_eq!(
        default_options().svg(),
        concat!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="800" height="600" viewBox="0 0 800 600">"#,
            "\n",
            r##"  <rect width="100%" height="100%" fill="#cccccc" />"##,
            "\n",
            r##"  <text x="50%" y="50%" text-anchor="middle" dominant-baseline="middle" font-family="sans-serif" font-weight="bold" font-size="75" fill="#666666">800x600</text>"##,
            "\n",
            "</svg>"
        )
    );
}

#[test]
fn the_preview_source_is_the_svg_as_encode_uri_component_writes_it() {
    let url = svg_data_url(&default_options().svg());
    let (head, body) = url.split_once(',').unwrap();
    assert_eq!(head, "data:image/svg+xml");
    assert_eq!(
        logic_url_codec::decode_component(body).unwrap(),
        default_options().svg()
    );
    assert!(body.starts_with("%3Csvg%20xmlns%3D%22http%3A%2F%2Fwww.w3.org"));
    assert!(!body.contains(['<', '>', '"', ' ', '\n', '#']));
}

/// The text is typed by the person, and is placed in the markup: each character
/// XML reads is written as an entity, so no text ends the element it is in or
/// starts another.
#[test]
fn typed_text_cannot_end_the_element_it_is_in() {
    let hostile = r#"</text><script>alert('x')</script><a href="x" onclick='y'>&amp;</a>"#;
    let svg = with(|o| o.text = hostile.to_owned()).svg();
    assert!(svg.contains(
        "&lt;/text&gt;&lt;script&gt;alert(&apos;x&apos;)&lt;/script&gt;&lt;a href=&quot;x&quot; \
         onclick=&apos;y&apos;&gt;&amp;amp;&lt;/a&gt;"
    ));
    // The five tags of the file, and nothing the text added.
    assert_eq!(svg.matches('<').count(), 5);
    assert_eq!(svg.matches('>').count(), 5);
    assert_eq!(svg.matches('"').count(), 30);
    assert!(!svg.contains("<script"));
}

/// `text.length` counts UTF-16 units: a character past U+FFFF is two.
#[test]
fn the_text_is_measured_in_utf_16_units() {
    let narrow = |text: &str| {
        font_size_of(&with(|o| (o.width, o.height, o.text) = (200, 200, text.to_owned())).svg())
    };
    assert!((narrow("abcdefgh") - 25.0).abs() < f64::EPSILON);
    // Eight emoji are sixteen units: 25 * 0.6 * 16 is past 160, 16 * 0.6 * 16 is not.
    assert!((narrow("😀😀😀😀😀😀😀😀") - 16.0).abs() < f64::EPSILON);
    assert!((narrow("ééééééééééééééééé") - 15.0).abs() < f64::EPSILON);
}

/// The size is an eighth of the shorter side, which is not a whole number, and
/// it is written as JavaScript writes it.
#[test]
fn the_font_size_is_written_with_its_fraction() {
    let svg = with(|o| (o.width, o.height) = (150, 150)).svg();
    assert!(svg.contains(r#"font-size="18.75""#));
    let long = "x".repeat(100);
    let svg = with(|o| (o.width, o.height, o.text) = (1200, 630, long)).svg();
    assert!(svg.contains(r#"font-size="15.75""#), "{svg}");
}

#[test]
fn the_text_is_never_taller_than_its_smallest_size() {
    let long = "x".repeat(20);
    let svg = with(|o| (o.width, o.height, o.text) = (150, 150, long)).svg();
    assert!(svg.contains(r#"font-size="10""#));
}

/// A text that takes exactly the width it may is not shrunk.
#[test]
fn a_text_that_takes_all_the_width_it_may_is_not_shrunk() {
    // 100 wide: 12.5 * 0.6 * 10 units is 75, under 80; 11 units is 82.5, over.
    let ten = with(|o| (o.width, o.height, o.text) = (100, 100, "a".repeat(10))).svg();
    assert!(ten.contains(r#"font-size="12.5""#));
    let eleven = with(|o| (o.width, o.height, o.text) = (100, 100, "a".repeat(11))).svg();
    assert!(eleven.contains(r#"font-size="11.5""#), "{eleven}");
    // 168 wide: it may take 134.4, which 14 units take at exactly 16.
    let exact = with(|o| (o.width, o.height, o.text) = (168, 168, "a".repeat(14))).svg();
    assert!(exact.contains(r#"font-size="16""#), "{exact}");
    // An eighth of 60 is 7.5, which is made 10.
    let small = with(|o| (o.width, o.height, o.text) = (60, 600, "a".repeat(8))).svg();
    assert!(small.contains(r#"font-size="10""#), "{small}");
}
