//! What `main`'s `HttpStatusCodes.tsx` draws that a form decides.

use dioxus::core::{AttributeValue, Mutation};

use logic_http_status_codes::{all, filter};

use super::*;

mod page;

use page::render;

fn typed(query: &str, category: Option<Category>) -> Form {
    let mut form = Form::default();
    form.type_query(query.to_owned());
    form.pick(category);
    form
}

#[test]
fn the_empty_page_has_the_search_box_with_its_label_and_placeholder() {
    let page = render(Form::default());
    assert!(page.has("Search"));
    assert_eq!(page.attrs("name"), ["status-search"]);
    assert_eq!(page.attrs("value"), [""]);
    assert_eq!(
        page.attrs("placeholder"),
        ["Search by code, name, or description..."]
    );
}

#[test]
fn the_class_buttons_are_all_then_each_class_by_its_digit() {
    let page = render(Form::default());
    for label in ["All", "1xx", "2xx", "3xx", "4xx", "5xx"] {
        assert!(page.has(label), "{label}");
    }
}

#[test]
fn only_the_button_of_the_class_shown_is_pressed() {
    assert_eq!(
        render(Form::default()).attrs("aria-pressed"),
        ["true", "false", "false", "false", "false", "false"]
    );
    let page = render(typed("", Some(Category::ClientError)));
    assert_eq!(
        page.attrs("aria-pressed"),
        ["false", "false", "false", "false", "true", "false"]
    );
}

#[test]
fn every_row_is_a_card_with_its_code_name_description_and_use_case() {
    let page = render(typed("404", None));
    for text in ["404", "Not Found", "💡 Invalid URL path, deleted resource"] {
        assert!(page.has(text), "{text}");
    }
    assert!(
        page.texts
            .iter()
            .any(|text| text.starts_with("The requested resource"))
    );
}

#[test]
fn a_search_shows_only_its_rows() {
    let page = render(typed("404", None));
    assert!(!page.has("200"));
    assert!(!page.has("OK"));
    assert!(!page.has(NO_MATCH));
}

#[test]
fn no_row_shows_the_empty_message_and_nothing_else_of_the_list() {
    let page = render(typed("zzzzz", Some(Category::Success)));
    assert!(page.has(NO_MATCH));
    assert!(!page.texts.iter().any(|text| text.ends_with(" Success")));
}

/// A render makes the text of a row from its last node to its first, so a
/// row's heading comes right after its code in `texts`: the code a heading
/// follows is the first of its class.
#[test]
fn with_every_class_a_heading_starts_each_class_once_in_table_order() {
    let page = render(Form::default());
    let mut codes = Vec::new();
    let mut starts = Vec::new();
    for text in &page.texts {
        if let Ok(code) = text.parse::<u16>() {
            codes.push(code);
        } else if text.contains("xx ") {
            starts.push((text.as_str(), codes.last().copied()));
        }
    }
    let first = |category: Category| filter("", Some(category)).first().map(|row| row.code);
    let expected: Vec<_> = Category::ALL
        .into_iter()
        .map(|category| (category.label(), first(category)))
        .collect();
    assert_eq!(starts, expected);
    assert_eq!(codes, all().map(|row| row.code).collect::<Vec<_>>());
}

#[test]
fn a_heading_is_spaced_from_what_is_above_it_except_the_first() {
    let classes = render(Form::default()).attrs("class").join("|");
    assert_eq!(classes.matches("mt-3 mb-2").count(), 4);
    assert_eq!(classes.matches("mb-2 border-b").count(), 5);
}

#[test]
fn a_class_alone_has_no_heading() {
    let page = render(typed("", Some(Category::Redirection)));
    assert!(!page.has("3xx Redirection"));
    assert!(page.has("300"));
    assert!(!page.has("200"));
}

#[test]
fn a_search_across_classes_heads_only_the_classes_it_found() {
    let page = render(typed("timeout", None));
    assert!(page.has("4xx Client Error"));
    assert!(page.has("5xx Server Error"));
    assert!(!page.has("2xx Success"));
}

#[test]
fn each_class_is_drawn_in_its_own_tint() {
    let tints = Category::ALL.map(tint);
    assert_eq!(
        tints,
        [
            "text-gray-400",
            "text-success",
            "text-info",
            "text-warning",
            "text-error"
        ]
    );
    let classes = render(typed("418", None)).attrs("class").join("|");
    assert!(classes.contains("font-mono text-body-lg font-bold text-warning"));
}
