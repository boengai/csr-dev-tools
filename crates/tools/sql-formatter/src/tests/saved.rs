//! What the Tool saves under `csr-dev-tools-sql-formatter`, held to what `main`
//! writes (`e2e/stored-values/golden.json`).

use super::*;

/// What `main` wrote, byte for byte, comes back as the selects and the source
/// it held (`…/current`: PostgreSQL with 4 spaces), and what the Tool saves
/// from them is that text again, in `main`'s order.
#[test]
fn what_main_saved_is_restored_and_written_back_as_it_was() {
    let text = r#"{"source":"select 1","dialect":"postgresql","indent":4}"#;
    let fields: Fields = serde_json::from_str(text).unwrap();
    let (source, choice) = fields.restored();
    assert_eq!(source, "select 1");
    let choice = choice.unwrap();
    assert_eq!(choice, picks("postgresql", "4"));
    let again = Fields::of(&source, &choice);
    assert_eq!(serde_json::to_string(&again).unwrap(), text);
}

/// Every dialect and both indents reach the fields they are saved in, and come
/// back out of them.
#[test]
fn each_select_is_saved_in_its_own_field() {
    for (value, dialect) in [
        ("sql", Dialect::Sql),
        ("postgresql", Dialect::Postgresql),
        ("mysql", Dialect::Mysql),
        ("sqlite", Dialect::Sqlite),
        ("bigquery", Dialect::Bigquery),
    ] {
        for indent in ["2", "4"] {
            let chosen = picks(value, indent);
            let fields = Fields::of("x", &chosen);
            assert_eq!(fields.dialect, dialect);
            assert_eq!(fields.indent.to_string(), indent);
            assert_eq!(fields.restored().1, Some(chosen));
        }
    }
}

/// The fields are `main`'s `INITIAL` in its key order. A saved dialect that is
/// none of the five is one the type cannot read (it is `persist` that gives it
/// the default, held to the goldens by its tests and by the persistence
/// journey, and keeps the indent beside it), and so the fields start from the
/// standard dialect and two spaces.
#[test]
fn the_fields_start_as_main_starts_them() {
    assert_eq!(
        serde_json::to_string(&Fields::default()).unwrap(),
        r#"{"source":"","dialect":"sql","indent":2}"#
    );
    assert!(serde_json::from_str::<Dialect>("\"zzz\"").is_err());
    let (source, choice) = Fields::default().restored();
    assert_eq!(source, "");
    assert_eq!(choice, Some(picks("sql", "2")));
}

/// A saved indent the select does not list is kept as it is: `main` formats
/// with it, so the Tool does, and writes it back unchanged.
#[test]
fn an_indent_the_select_does_not_list_is_kept() {
    let fields: Fields =
        serde_json::from_str(r#"{"source":"","dialect":"sql","indent":3}"#).unwrap();
    let choice = fields.restored().1.unwrap();
    assert_eq!(choice, picks("sql", "3"));
    assert_eq!(
        serde_json::to_string(&Fields::of("", &choice)).unwrap(),
        r#"{"source":"","dialect":"sql","indent":3}"#
    );
}

/// What the selects hold when a value is no dialect or no width is read as the
/// default, and not as something that fails.
#[test]
fn a_choice_that_is_nothing_is_saved_as_the_default() {
    let fields = Fields::of("x", &picks("zzz", "nope"));
    assert_eq!(fields.restored().1, Some(picks("sql", "2")));
    assert_eq!(Fields::of("x", "").restored().1, Some(picks("sql", "2")));
    // A width that does not fit the field is not saved as one.
    assert_eq!(
        Fields::of("x", &picks("sql", "300")).restored().1,
        Some(picks("sql", "2"))
    );
}
