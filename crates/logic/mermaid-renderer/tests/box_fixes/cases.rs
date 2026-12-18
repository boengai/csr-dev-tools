//! The cases of `box_fixes.json`: the source, and the source the `box` rule
//! gives (`null` where it gives none). `parses` and `fixedParses` are what the
//! real Mermaid said of each, which the spec in `tests/javascript` asks again.

use serde::Deserialize;

use super::{box_fix, lost_words};

#[derive(Deserialize)]
struct Case {
    name: String,
    source: String,
    fixed: Option<String>,
    parses: bool,
    #[serde(rename = "fixedParses")]
    fixed_parses: Option<bool>,
}

fn cases() -> serde_json::Result<Vec<Case>> {
    serde_json::from_str(include_str!("../box_fixes.json"))
}

#[test]
fn each_case_is_fixed_as_the_file_says() {
    let cases = cases().unwrap();
    assert!(cases.len() >= 70, "the file lost cases");
    for case in cases {
        assert_eq!(box_fix(&case.source), case.fixed, "{}", case.name);
    }
}

#[test]
fn a_fix_is_offered_for_a_source_that_does_not_parse_and_it_parses() {
    let (mut fixed, mut left) = (0, 0);
    for case in cases().unwrap() {
        if case.fixed.is_none() {
            assert_eq!(case.fixed_parses, None, "{}", case.name);
            continue;
        }
        assert!(!case.parses, "{} is offered a fix and parses", case.name);
        fixed += 1;
        left += usize::from(case.fixed_parses == Some(false));
    }
    assert!(fixed >= 55, "{fixed} fixed cases");
    // One source has a second fault that is not a box.
    assert_eq!(left, 1);
}

#[test]
fn a_fixed_source_has_no_box_left_to_fix_and_no_word_missing() {
    for case in cases().unwrap() {
        let Some(fixed) = case.fixed else { continue };
        assert_eq!(box_fix(&fixed), None, "{}", case.name);
        assert_eq!(
            lost_words(&case.source, &fixed),
            Vec::<&str>::new(),
            "{}",
            case.name
        );
    }
}
