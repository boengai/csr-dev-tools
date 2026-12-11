//! What the dialog draws for a state.

use std::cell::RefCell;
use std::rc::Rc;

use dioxus::prelude::*;
use logic_regex::{Match, Segment};

use super::page::{Page, render};
use crate::matches::{MatchList, more};
use crate::session::{Flags, Found, PAGE_SIZE};
use crate::view::{PRESETS, Screen, heading};

thread_local! {
    static STATE: RefCell<State> = RefCell::default();
}

/// The state a render is made for.
#[derive(Clone, Default)]
struct State {
    error: Option<String>,
    pending: bool,
    found: Option<Rc<Found>>,
}

fn screen() -> Element {
    let State {
        error,
        pending,
        found,
    } = STATE.with_borrow(Clone::clone);
    rsx! {
        Screen {
            pattern: "",
            flags: Flags::default(),
            text: "",
            error,
            pending,
            found,
            limit: PAGE_SIZE,
            on_edit: move |_| {},
            on_more: move |()| {},
            on_fault: move |_| {},
        }
    }
}

fn drawn(state: State) -> Page {
    STATE.set(state);
    render(screen)
}

fn found(matches: Vec<Match>, capped: bool) -> State {
    let found = Found {
        capped,
        copy: logic_regex::copy_text(&matches),
        matches,
        segments: vec![
            Segment {
                is_match: false,
                text: "say ".to_owned(),
            },
            Segment {
                is_match: true,
                text: "hello".to_owned(),
            },
        ],
    };
    State {
        found: Some(Rc::new(found)),
        ..State::default()
    }
}

fn hello() -> Match {
    Match {
        full_match: "hello".to_owned(),
        groups: vec![Some("hel".to_owned()), None],
        index: 4,
        named_groups: Some(vec![("tail".to_owned(), None)]),
    }
}

#[test]
fn it_opens_with_the_presets_the_flags_and_the_placeholders() {
    let page = drawn(State::default());
    for said in [
        "Presets:",
        "Email",
        "URL",
        "IPv4",
        "UUID",
        "Hex color",
        "Pattern",
        "Test String",
        "Output",
        "Highlighted matches will appear here...",
    ] {
        assert!(page.says(said), "{said}: {:?}", page.texts);
    }
    for flag in ["g", "i", "m"] {
        assert!(page.names(&format!("Toggle {flag} flag")), "{flag}");
    }
    assert_eq!(page.attrs("aria-pressed"), ["true", "false", "false"]);
    assert_eq!(page.attrs("placeholder"), [r"\d+"]);
    assert!(!page.names("Copy matches to clipboard"));
    assert_eq!(page.attrs("role"), Vec::<&str>::new());
}

#[test]
fn a_result_has_its_count_highlight_cards_and_copy_button() {
    let page = drawn(found(vec![hello()], false));
    for said in [
        "1 match found",
        "say ",
        "hello",
        "Match 1:",
        "\"hello\"",
        " at index 4",
        "Group 1: ",
        "hel",
        "Group 2: ",
        "undefined",
        "tail: ",
    ] {
        assert!(page.says(said), "{said}: {:?}", page.texts);
    }
    assert!(page.names("Copy matches to clipboard"));
    assert!(!page.says("Showing first 5,000 matches"));
    assert!(!page.says("Highlighted matches will appear here..."));
    let classes = page.attrs("class");
    assert!(classes.contains(&"rounded-xs bg-primary/20 text-primary"));
}

/// A group that took no part reads `undefined`, in italics, whether it is
/// numbered or named (#885): `main` drew the named one blank.
#[test]
fn a_named_group_that_took_no_part_reads_undefined_like_a_numbered_one() {
    let page = drawn(found(vec![hello()], false));
    let undefined = page
        .texts
        .iter()
        .filter(|text| *text == "undefined")
        .count();
    assert_eq!(undefined, 2, "{:?}", page.texts);
    let italic = page
        .attrs("class")
        .into_iter()
        .filter(|class| class.contains("italic"))
        .count();
    assert_eq!(italic, 2);
}

/// A named group that matched the empty string is not one that took no part.
#[test]
fn a_named_group_that_matched_nothing_stays_empty() {
    let mut empty = hello();
    empty.groups = Vec::new();
    empty.named_groups = Some(vec![("tail".to_owned(), Some(String::new()))]);
    let page = drawn(found(vec![empty], false));
    assert!(page.says("tail: "), "{:?}", page.texts);
    assert!(!page.says("undefined"), "{:?}", page.texts);
}

/// Copy takes the same words as the cards, and is made once per result, with
/// the matches, not when the cards are drawn.
#[test]
fn copy_says_undefined_for_both_kinds_of_group() {
    let state = found(vec![hello()], false);
    let copy = state.found.unwrap().copy.clone();
    assert_eq!(
        copy,
        "Match 1: \"hello\" at index 4\n  Group 1: hel\n  Group 2: undefined\n  tail: undefined"
    );
}

/// The highlighted text wraps a long unbroken line instead of scrolling
/// sideways (#885), and still shows newlines and runs of spaces.
#[test]
fn the_highlighted_text_wraps_a_long_line_and_keeps_its_spaces() {
    for state in [State::default(), found(vec![hello()], false)] {
        let page = drawn(state);
        let panel: Vec<&str> = page
            .attrs("class")
            .into_iter()
            .filter(|class| class.contains("whitespace-pre-wrap"))
            .collect();
        assert_eq!(panel.len(), 1, "{:?}", page.attrs("class"));
        assert!(panel[0].split(' ').any(|class| class == "wrap-break-word"));
    }
}

#[test]
fn no_match_keeps_the_text_and_has_no_cards_or_copy_button() {
    let page = drawn(found(Vec::new(), false));
    assert!(page.says("0 matches found"), "{:?}", page.texts);
    assert!(page.says("say "));
    assert!(!page.names("Copy matches to clipboard"));
    assert!(!page.says("Match 1:"));
}

#[test]
fn a_capped_result_says_so() {
    let page = drawn(found(vec![hello()], true));
    assert!(page.says("Showing first 5,000 matches"));
}

#[test]
fn an_error_is_in_the_status_slot() {
    let page = drawn(State {
        error: Some("Unterminated group".to_owned()),
        ..State::default()
    });
    assert!(page.says("Unterminated group"));
    assert_eq!(page.attrs("role"), ["alert"]);
    assert!(page.says("Output"));
}

#[test]
fn the_heading_says_computing_over_what_is_there() {
    assert_eq!(heading(true, None), "Computing...");
    assert_eq!(heading(true, Some(3)), "Computing...");
    assert_eq!(heading(false, None), "Output");
    assert_eq!(heading(false, Some(0)), "0 matches found");
    assert_eq!(heading(false, Some(1)), "1 match found");
    assert_eq!(heading(false, Some(5000)), "5000 matches found");
}

#[test]
fn a_page_of_cards_offers_the_rest() {
    assert_eq!(more(200, 200), None);
    assert_eq!(more(3, 200), None);
    assert_eq!(more(201, 200).as_deref(), Some("Show 1 more (1 hidden)"));
    assert_eq!(
        more(5000, 200).as_deref(),
        Some("Show 200 more (4800 hidden)")
    );
    assert_eq!(
        more(5000, 4900).as_deref(),
        Some("Show 100 more (100 hidden)")
    );
}

#[test]
fn only_a_page_of_cards_is_drawn() {
    fn list() -> Element {
        let State { found, .. } = STATE.with_borrow(Clone::clone);
        rsx! {
            if let Some(found) = found {
                MatchList { found, limit: 2, on_more: move |()| {} }
            }
        }
    }
    STATE.set(found(vec![hello(), hello(), hello()], false));
    let page = render(list);
    assert!(
        page.says("Match 2:") && !page.says("Match 3:"),
        "{:?}",
        page.texts
    );
    assert!(page.says("Show 1 more (1 hidden)"));
}

#[test]
fn the_presets_are_main_s() {
    let patterns: Vec<&str> = PRESETS.iter().map(|(_, pattern)| *pattern).collect();
    assert_eq!(
        patterns,
        [
            "[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\\.[A-Za-z]{2,}",
            "https?://[^\\s]+",
            "\\b(?:\\d{1,3}\\.){3}\\d{1,3}\\b",
            "[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12}",
            "#(?:[0-9a-fA-F]{3}){1,2}\\b",
        ]
    );
}
