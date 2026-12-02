//! The cases of `main`'s `src/utils/http-status.spec.ts`, in its order.

use super::*;

fn codes(rows: &[&Status]) -> Vec<u16> {
    rows.iter().map(|row| row.code).collect()
}

fn in_category(category: Category) -> usize {
    all().filter(|row| row.category == category).count()
}

#[test]
fn has_1xx_codes() {
    assert!(in_category(Category::Informational) > 0);
}

#[test]
fn has_2xx_codes() {
    assert!(in_category(Category::Success) > 0);
}

#[test]
fn has_4xx_codes() {
    assert!(in_category(Category::ClientError) >= 29);
}

#[test]
fn filters_by_text_not_found_matches_404() {
    assert!(filter("not found", None).iter().any(|row| row.code == 404));
}

#[test]
fn filters_by_code_200() {
    assert_eq!(codes(&filter("200", None)), [200]);
}

#[test]
fn filters_by_category() {
    let found = filter("", Some(Category::ServerError));
    assert!(
        found
            .iter()
            .all(|row| row.category == Category::ServerError)
    );
    assert_ne!(found.len(), 0);
}

#[test]
fn filters_by_category_and_text() {
    let found = filter("timeout", Some(Category::ServerError));
    assert!(found.iter().any(|row| row.code == 504));
}

#[test]
fn returns_empty_for_no_match() {
    assert_eq!(filter("zzzzz", None).len(), 0);
}

#[test]
fn every_entry_has_all_required_fields() {
    // The types hold the number and the category; the text is what is left.
    for row in all() {
        assert!(!row.name.is_empty(), "{}", row.code);
        assert!(!row.description.is_empty(), "{}", row.code);
        assert!(!row.use_case.is_empty(), "{}", row.code);
    }
}
