//! The six formats' texts, which each Tool box and journey find them by.

use super::*;

fn each(read: impl Fn(Format) -> &'static str) -> Vec<&'static str> {
    Format::ALL.into_iter().map(read).collect()
}

#[test]
fn the_boxes_come_in_main_s_order() {
    assert_eq!(
        each(Format::label),
        ["Hex", "RGB", "OKLCH", "HSL", "LAB", "LCH"]
    );
}

#[test]
fn the_keys_are_what_logic_color_takes() {
    assert_eq!(
        each(Format::key),
        ["hex", "rgb", "oklch", "hsl", "lab", "lch"]
    );
    for format in Format::ALL {
        // A key `logic-color` does not know is an error of its own, not a colour error.
        let message = logic_color::convert_color("", format.key()).unwrap_err();
        assert!(
            !message.starts_with("Unsupported color format"),
            "{message}"
        );
    }
}

#[test]
fn the_placeholders() {
    assert_eq!(
        each(Format::placeholder),
        [
            "#000 or #000000",
            "rgb(0, 0, 0)",
            "oklch(0 0 0)",
            "hsl(0 0% 0%)",
            "lab(0 0 0)",
            "lch(0 0 0)",
        ]
    );
}

#[test]
fn the_error_of_each_format() {
    assert_eq!(
        each(Format::error_message),
        [
            "Enter a valid hex color (e.g., #3B82F6)",
            "Enter a valid RGB color (e.g., rgb(59, 130, 246))",
            "Enter a valid OKLCH color (e.g., oklch(0.65 0.20 260))",
            "Enter a valid HSL color (e.g., hsl(217 91% 60%))",
            "Enter a valid LAB color (e.g., lab(54 -4 49))",
            "Enter a valid LCH color (e.g., lch(54 49 97))",
        ]
    );
}

#[test]
fn each_box_holds_its_own_text() {
    let mut fields = Fields::default();
    for (n, format) in Format::ALL.into_iter().enumerate() {
        fields.set(format, n.to_string());
    }
    assert_eq!(each_text(&fields), ["0", "1", "2", "3", "4", "5"]);
    assert_eq!(
        each_text(&Fields::only(Format::Lab, "x".to_owned())),
        ["", "", "", "", "x", ""]
    );
}

fn each_text(fields: &Fields) -> Vec<&str> {
    Format::ALL
        .into_iter()
        .map(|format| fields.get(format))
        .collect()
}
