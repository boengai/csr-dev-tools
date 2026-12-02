//! `NumberBaseConverter.dom.spec.tsx` and the handlers of
//! `NumberBaseConverter.tsx`, case for case, and what each part does alone.

use super::*;

/// What the four boxes show, top to bottom.
fn shown(fields: &Fields) -> [&str; 4] {
    Field::ALL.map(|field| fields.value(field))
}

/// A box typed in and solved, as the Tool does after its pause.
fn typed(fields: &mut Fields, field: Field, value: &str) {
    let job = fields.type_into(field, value.to_owned());
    fields.solved(&job.unwrap());
}

fn after(field: Field, value: &str) -> Fields {
    let mut fields = Fields::default();
    typed(&mut fields, field, value);
    fields
}

/// `NumberBaseConverter.dom.spec.tsx` › adopts converted values into the
/// other fields after typing in one base.
#[test]
fn typing_in_decimal_fills_the_other_bases_and_clearing_it_empties_all() {
    let mut fields = after(Field::Decimal, "42");
    assert_eq!(shown(&fields), ["101010", "52", "42", "2a"]);
    assert_eq!(fields.error(), None);
    assert_eq!(fields.type_into(Field::Decimal, String::new()), None);
    assert_eq!(shown(&fields), ["", "", "", ""]);
}

#[test]
fn every_box_converts_into_the_other_three() {
    for (field, text) in [
        (Field::Binary, "101010"),
        (Field::Octal, "52"),
        (Field::Decimal, "42"),
        (Field::Hex, "2a"),
    ] {
        assert_eq!(
            shown(&after(field, text)),
            ["101010", "52", "42", "2a"],
            "{field:?}"
        );
    }
}

#[test]
fn a_box_keeps_its_text_as_typed() {
    let fields = after(Field::Hex, " FF ");
    assert_eq!(shown(&fields), ["11111111", "377", "255", " FF "]);
    let fields = after(Field::Binary, "00101");
    assert_eq!(shown(&fields), ["00101", "5", "5", "5"]);
}

#[test]
fn the_box_takes_what_is_typed_before_it_is_solved() {
    let mut fields = Fields::default();
    let job = fields.type_into(Field::Octal, "7".to_owned());
    assert_eq!(shown(&fields), ["", "7", "", ""]);
    assert_eq!(job.unwrap().field, Field::Octal);
    let job = fields.type_into(Field::Octal, "77".to_owned());
    assert_eq!(shown(&fields), ["", "77", "", ""]);
    assert_eq!(job.unwrap().value, "77");
}

#[test]
fn a_digit_the_base_does_not_have_is_refused_and_the_other_boxes_clear() {
    let mut fields = after(Field::Decimal, "42");
    typed(&mut fields, Field::Binary, "102");
    assert_eq!(shown(&fields), ["102", "", "", ""]);
    assert_eq!(fields.error(), Some("Invalid character for base 2"));
    typed(&mut fields, Field::Hex, "2g");
    assert_eq!(shown(&fields), ["", "", "", "2g"]);
    assert_eq!(fields.error(), Some("Invalid character for base 16"));
}

#[test]
fn what_is_no_digit_is_refused() {
    for (field, text) in [
        (Field::Decimal, "-1"),
        (Field::Decimal, "1.5"),
        (Field::Hex, "0x2a"),
        (Field::Decimal, "4 2"),
        (Field::Decimal, "1_000"),
        (Field::Hex, "٣"),
    ] {
        let fields = after(field, text);
        assert_eq!(
            fields.error(),
            Some(format!("Invalid character for base {}", field.base()).as_str()),
            "{text:?}"
        );
    }
}

#[test]
fn a_number_past_u128_cannot_be_written_in_the_other_bases() {
    let too_large = "340282366920938463463374607431768211456";
    let fields = after(Field::Decimal, too_large);
    assert_eq!(shown(&fields), ["", "", too_large, ""]);
    assert_eq!(
        fields.error(),
        Some("Conversion failed — please check your input")
    );
    let largest = "340282366920938463463374607431768211455";
    assert_eq!(after(Field::Decimal, largest).error(), None);
}

#[test]
fn the_digits_are_checked_before_the_size() {
    let fields = after(Field::Decimal, &format!("{}!", "9".repeat(40)));
    assert_eq!(fields.error(), Some("Invalid character for base 10"));
}

#[test]
fn a_solve_that_succeeds_takes_the_error_away() {
    let mut fields = after(Field::Binary, "2");
    assert!(fields.error().is_some());
    typed(&mut fields, Field::Binary, "11");
    assert_eq!(fields.error(), None);
    assert_eq!(shown(&fields), ["11", "3", "3", "3"]);
}

#[test]
fn the_error_stays_while_the_next_change_waits_to_be_solved() {
    let mut fields = after(Field::Binary, "2");
    let job = fields.type_into(Field::Binary, "21".to_owned());
    assert!(job.is_some());
    assert_eq!(fields.error(), Some("Invalid character for base 2"));
    assert_eq!(shown(&fields), ["21", "", "", ""]);
}

#[test]
fn clearing_a_box_takes_the_error_and_every_box_away() {
    let mut fields = after(Field::Hex, "zz");
    assert!(fields.error().is_some());
    assert_eq!(fields.type_into(Field::Hex, String::new()), None);
    assert_eq!(fields, Fields::default());
}

/// Blank is JavaScript's `trim`: U+FEFF is blank, U+0085 is not.
#[test]
fn blank_is_what_javascript_trims() {
    for blank in [" ", " \t\r\n", "\u{feff}", "\u{a0}", "\u{3000}", "\u{2028}"] {
        let mut fields = after(Field::Decimal, "42");
        assert_eq!(fields.type_into(Field::Binary, blank.to_owned()), None);
        assert_eq!(fields, Fields::default(), "{blank:?}");
    }
    let mut fields = Fields::default();
    assert!(
        fields
            .type_into(Field::Decimal, "\u{85}".to_owned())
            .is_some()
    );
}

/// `trim` for the digits check is Rust's, which takes U+0085 as space: the
/// text is valid, and then no number can be read from it.
#[test]
fn a_text_that_is_only_u0085_is_valid_and_then_fails_to_convert() {
    let fields = after(Field::Decimal, "\u{85}");
    assert_eq!(
        fields.error(),
        Some("Conversion failed — please check your input")
    );
    assert_eq!(shown(&fields), ["", "", "\u{85}", ""]);
}

#[test]
fn surrounding_space_is_dropped_by_the_conversion_and_kept_in_the_box() {
    let fields = after(Field::Decimal, "\t42\n");
    assert_eq!(shown(&fields), ["101010", "52", "\t42\n", "2a"]);
}

#[test]
fn a_box_is_named_and_labelled_as_on_main() {
    let rows: Vec<_> = Field::ALL
        .iter()
        .map(|field| {
            (
                field.label(),
                field.base(),
                field.name(),
                field.placeholder(),
            )
        })
        .collect();
    assert_eq!(
        rows,
        [
            ("Binary", 2, "binary", "101010"),
            ("Octal", 8, "octal", "52"),
            ("Decimal", 10, "decimal", "42"),
            ("Hexadecimal", 16, "hex", "2a"),
        ]
    );
}
