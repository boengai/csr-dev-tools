use super::*;
use crate::test_support::texts;

#[test]
fn an_empty_slot_says_nothing() {
    fn app() -> Element {
        rsx! {
            ToolStatus { error: None }
        }
    }
    assert_eq!(texts(app), Vec::<String>::new());
}

#[test]
fn each_notice_is_said_while_there_is_no_error() {
    fn app() -> Element {
        rsx! {
            ToolStatus {
                error: None,
                notices: vec!["File exceeds 30 KB".to_owned(), "Another".to_owned()],
            }
        }
    }
    assert_eq!(texts(app), ["File exceeds 30 KB", "Another"]);
}

#[test]
fn an_error_leaves_no_notice_beside_it() {
    fn app() -> Element {
        rsx! {
            ToolStatus {
                error: Some("Invalid data URI format".to_owned()),
                notices: vec!["File exceeds 30 KB".to_owned()],
            }
        }
    }
    assert_eq!(texts(app), ["Invalid data URI format"]);
}

#[test]
fn two_notices_that_say_the_same_are_both_said() {
    fn app() -> Element {
        rsx! {
            ToolStatus {
                error: None,
                notices: vec!["Same".to_owned(), "Same".to_owned()],
            }
        }
    }
    assert_eq!(texts(app), ["Same", "Same"]);
}
