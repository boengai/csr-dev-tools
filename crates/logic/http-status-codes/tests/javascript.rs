//! The differential test for the table and the search: each against what
//! `main`'s `src/utils/http-status.ts` held and answered in Node, over
//! `javascript/corpus.json`. `javascript/corpus.mjs` writes the corpus. The
//! table is compared row for row, in order. The searches cover where
//! JavaScript's `trim` and `toLowerCase` and Rust's differ: U+0085 and U+FEFF
//! at either end of a query, and letters that fold by more than one rule.

use logic_http_status_codes::{Category, all, filter};
use serde::Deserialize;

#[derive(Deserialize)]
struct Row {
    category: String,
    code: u16,
    name: String,
    description: String,
    #[serde(rename = "useCase")]
    use_case: String,
}

#[derive(Deserialize)]
struct Search {
    query: String,
    category: Option<String>,
    codes: Vec<u16>,
}

#[derive(Deserialize)]
struct Corpus {
    table: Vec<Row>,
    filters: Vec<Search>,
}

#[test]
fn every_row_is_main_s_row_in_main_s_order() {
    let corpus: Corpus = serde_json::from_str(include_str!("javascript/corpus.json")).unwrap();
    let ours: Vec<_> = all().collect();
    assert_eq!(ours.len(), corpus.table.len());
    for (ours, theirs) in ours.into_iter().zip(&corpus.table) {
        assert_eq!(ours.code, theirs.code);
        assert_eq!(ours.category.label(), theirs.category, "{}", ours.code);
        assert_eq!(ours.name, theirs.name, "{}", ours.code);
        assert_eq!(ours.description, theirs.description, "{}", ours.code);
        assert_eq!(ours.use_case, theirs.use_case, "{}", ours.code);
    }
}

#[test]
fn every_search_finds_what_javascript_finds() {
    let corpus: Corpus = serde_json::from_str(include_str!("javascript/corpus.json")).unwrap();
    assert!(corpus.filters.len() > 3000, "the corpus lost its searches");
    for search in corpus.filters {
        let category = search.category.as_deref().map(|label| {
            *Category::ALL
                .iter()
                .find(|category| category.label() == label)
                .unwrap()
        });
        let found: Vec<u16> = filter(&search.query, category)
            .iter()
            .map(|row| row.code)
            .collect();
        assert_eq!(
            found, search.codes,
            "{:?} in {:?}",
            search.query, search.category
        );
    }
}
