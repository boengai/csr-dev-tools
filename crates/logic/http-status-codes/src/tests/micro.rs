//! What each part of the filter does, one part at a time.

use super::*;

fn codes(query: &str, category: Option<Category>) -> Vec<u16> {
    filter(query, category).iter().map(|row| row.code).collect()
}

#[test]
fn the_table_is_in_order_with_each_category_in_one_run() {
    let rows: Vec<_> = all().collect();
    assert_eq!(rows.len(), 62);
    let mut seen = Vec::new();
    for pair in rows.windows(2) {
        assert!(pair[0].code < pair[1].code, "{}", pair[1].code);
    }
    for row in rows {
        if seen.last() != Some(&row.category) {
            assert!(!seen.contains(&row.category), "{}", row.code);
            seen.push(row.category);
        }
    }
    assert_eq!(seen, Category::ALL);
}

#[test]
fn a_code_sits_in_the_category_of_its_first_digit() {
    for row in all() {
        let digit = row.code / 100;
        assert_eq!(row.category.short(), format!("{digit}xx"), "{}", row.code);
        assert!(row.category.label().starts_with(row.category.short()));
    }
}

#[test]
fn the_labels_are_main_s() {
    let labels: Vec<_> = Category::ALL.iter().map(|c| c.label()).collect();
    assert_eq!(
        labels,
        [
            "1xx Informational",
            "2xx Success",
            "3xx Redirection",
            "4xx Client Error",
            "5xx Server Error"
        ]
    );
}

#[test]
fn a_blank_query_keeps_every_row_of_the_category() {
    assert_eq!(codes("", None).len(), 62);
    assert_eq!(codes("   ", None).len(), 62);
    assert_eq!(codes("\t\n\u{a0}\u{feff}", None).len(), 62);
    assert_eq!(
        codes(" ", Some(Category::Informational)),
        [100, 101, 102, 103]
    );
}

#[test]
fn u0085_is_not_blank_to_javascript() {
    assert_eq!(codes("\u{85}", None), Vec::<u16>::new());
}

#[test]
fn a_query_is_not_trimmed_before_it_is_looked_for() {
    assert_eq!(codes("404", None), [404]);
    assert_eq!(codes(" 404", None), Vec::<u16>::new());
    assert_eq!(codes("404 ", None), Vec::<u16>::new());
}

#[test]
fn a_part_of_a_code_matches() {
    assert_eq!(
        codes("20", Some(Category::Success)),
        [200, 201, 202, 203, 204, 205, 206, 207, 208]
    );
    assert!(codes("4", None).contains(&404));
}

#[test]
fn a_code_matches_through_its_digits_alone() {
    // 404's own text never holds "404", so only the code can have matched.
    let row = all().find(|row| row.code == 404).unwrap();
    assert!(
        ![row.name, row.description, row.use_case]
            .iter()
            .any(|text| text.contains("404"))
    );
    assert_eq!(codes("404", None), [404]);
}

#[test]
fn the_name_alone_matches() {
    assert_eq!(codes("teapot", None), [418]);
}

#[test]
fn the_description_alone_matches() {
    let row = all().find(|row| row.code == 100).unwrap();
    assert!(row.description.contains("request headers"));
    assert_eq!(
        codes("request headers", Some(Category::Informational)),
        [100]
    );
}

#[test]
fn the_use_case_alone_matches() {
    assert_eq!(codes("websocket upgrade handshake", None), [101]);
}

#[test]
fn case_is_folded_both_ways() {
    assert_eq!(codes("NOT FOUND", None), codes("not found", None));
    assert_eq!(codes("NoT fOuNd", None), codes("not found", None));
    assert!(codes("OK", None).contains(&200));
}

#[test]
fn a_category_narrows_a_query() {
    assert_eq!(codes("timeout", Some(Category::ClientError)), [408]);
    assert_eq!(codes("timeout", Some(Category::ServerError)), [504]);
    assert_eq!(codes("timeout", Some(Category::Success)), Vec::<u16>::new());
}

#[test]
fn the_rows_keep_the_order_of_the_table() {
    let found = codes("e", None);
    assert!(found.len() > 40);
    assert!(found.windows(2).all(|pair| pair[0] < pair[1]));
}

#[test]
fn no_category_is_every_category() {
    let mut all_of_them = Vec::new();
    for category in Category::ALL {
        all_of_them.extend(codes("", Some(category)));
    }
    assert_eq!(all_of_them, codes("", None));
}
