use logic_number_base::{Field, Fields};

use super::page::render;

fn typed(field: Field, text: &str) -> Fields {
    let mut fields = Fields::default();
    let job = fields.type_into(field, text.to_owned());
    fields.solved(&job.unwrap());
    fields
}

#[test]
fn the_empty_page_has_four_empty_boxes_in_main_s_order() {
    let page = render(Fields::default());
    assert_eq!(page.attrs("name"), ["binary", "octal", "decimal", "hex"]);
    assert_eq!(page.attrs("value"), ["", "", "", ""]);
    assert_eq!(page.attrs("placeholder"), ["101010", "52", "42", "2a"]);
}

#[test]
fn each_box_is_labelled_with_its_base() {
    let page = render(Fields::default());
    for label in [
        "Binary (base 2)",
        "Octal (base 8)",
        "Decimal (base 10)",
        "Hexadecimal (base 16)",
    ] {
        assert_eq!(page.count(label), 1, "{label}");
    }
}

#[test]
fn a_converted_number_shows_in_every_box() {
    let page = render(typed(Field::Decimal, "42"));
    assert_eq!(page.attrs("value"), ["101010", "52", "42", "2a"]);
}

#[test]
fn each_box_has_a_copy_button_named_by_it() {
    let labels = render(typed(Field::Decimal, "42"))
        .attrs("aria-label")
        .join("|");
    for name in ["Binary", "Octal", "Decimal", "Hexadecimal"] {
        assert!(
            labels.contains(&format!("Copy {name} to clipboard")),
            "{name}"
        );
    }
}

#[test]
fn a_refused_number_shows_its_message_and_its_box_alone() {
    let page = render(typed(Field::Binary, "12"));
    assert_eq!(page.count("Invalid character for base 2"), 1);
    assert_eq!(page.attrs("value"), ["12", "", "", ""]);
}

#[test]
fn the_message_shows_only_after_a_refusal() {
    assert_eq!(
        render(typed(Field::Octal, "17")).count("Invalid character for base 8"),
        0
    );
    assert_eq!(
        render(typed(Field::Octal, "18")).count("Invalid character for base 8"),
        1
    );
}
