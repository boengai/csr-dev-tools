//! What `main`'s `HttpStatusCodes.tsx` and its journey (`e2e/data-tools.spec.ts`)
//! do with the search box and the class buttons.

use super::*;

fn codes(form: &Form) -> Vec<u16> {
    form.rows().into_iter().map(|row| row.code).collect()
}

#[test]
fn a_new_form_shows_every_row_of_every_class() {
    let form = Form::default();
    assert_eq!(form.query(), "");
    assert_eq!(form.category(), None);
    assert_eq!(codes(&form).len(), 62);
}

#[test]
fn typing_404_finds_not_found_alone() {
    let mut form = Form::default();
    form.type_query("404".to_owned());
    assert_eq!(form.query(), "404");
    assert_eq!(codes(&form), [404]);
    assert_eq!(form.rows().first().map(|row| row.name), Some("Not Found"));
}

#[test]
fn a_class_narrows_the_rows_and_all_widens_them_again() {
    let mut form = Form::default();
    form.pick(Some(Category::Informational));
    assert_eq!(form.category(), Some(Category::Informational));
    assert_eq!(codes(&form), [100, 101, 102, 103]);
    form.pick(None);
    assert_eq!(codes(&form).len(), 62);
}

#[test]
fn a_class_and_a_query_both_hold() {
    let mut form = Form::default();
    form.type_query("timeout".to_owned());
    assert_eq!(codes(&form), [408, 504]);
    form.pick(Some(Category::ServerError));
    assert_eq!(codes(&form), [504]);
    form.type_query(String::new());
    assert_eq!(codes(&form).len(), 11);
}

#[test]
fn a_query_that_matches_nothing_leaves_no_rows() {
    let mut form = Form::default();
    form.type_query("zzzzz".to_owned());
    assert_eq!(form.rows().len(), 0);
}

#[test]
fn the_query_is_kept_as_typed() {
    let mut form = Form::default();
    form.type_query("  Not Found ".to_owned());
    assert_eq!(form.query(), "  Not Found ");
}
