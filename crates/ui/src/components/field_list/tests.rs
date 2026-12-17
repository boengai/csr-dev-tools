use super::*;

#[test]
fn a_row_copies_what_it_shows() {
    assert_eq!(Field::new("Header", "{}").copied(), "{}");
}

#[test]
fn a_row_given_a_copy_copies_that_and_shows_its_own() {
    let field = Field::new("Payload", "shown // date").copying("raw");
    assert_eq!(field.copied(), "raw");
    assert_eq!(field.value, "shown // date");
}

/// An empty copy is the Tool's word: the button is disabled, not filled in
/// with what the row shows.
#[test]
fn a_row_given_an_empty_copy_copies_nothing() {
    assert_eq!(Field::new("Payload", "shown").copying("").copied(), "");
}

#[test]
fn a_row_without_copy_keeps_the_value_it_was_given() {
    let field = Field::new("Expiry", "Valid").copying("x").without_copy();
    assert!(!field.copy);
    assert_eq!(field.copied(), "x");
}
