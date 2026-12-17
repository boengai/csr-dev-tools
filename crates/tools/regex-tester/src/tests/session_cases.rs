//! What the fields and a run leave in the dialog, `main`'s `useToolFields`.

use logic_regex::{Answer, Match};

use super::engine::Fake;
use crate::session::{Edit, Flag, Flags, PAGE_SIZE, Session, edited};

fn edit(session: &mut Session, edit: Edit) -> Option<u64> {
    edited(session, &Fake::default(), edit)
}

fn pattern(session: &mut Session, pattern: &str) -> Option<u64> {
    edit(session, Edit::Pattern(pattern.to_owned()))
}

fn text(session: &mut Session, text: &str) -> Option<u64> {
    edit(session, Edit::Text(text.to_owned()))
}

fn answer(matched: &str) -> Answer {
    Answer {
        capped: true,
        error: None,
        matches: vec![Match {
            full_match: matched.to_owned(),
            ..Match::default()
        }],
    }
}

/// A session that shows a match of "a" in "ab".
fn showing() -> Session {
    let mut session = Session::default();
    text(&mut session, "ab");
    let ticket = pattern(&mut session, "a").unwrap();
    session.finish(ticket, Some(Ok(answer("a"))));
    session
}

#[test]
fn it_opens_empty_with_g_on() {
    let session = Session::default();
    assert!(session.pattern.is_empty() && session.text.is_empty());
    assert!(session.found.is_none() && session.error.is_none() && !session.pending);
    assert_eq!(session.flags.text(), "g");
    assert_eq!(session.limit, PAGE_SIZE);
}

#[test]
fn the_flags_are_given_in_the_order_g_i_m() {
    let mut session = Session::default();
    edit(&mut session, Edit::Flag(Flag::Multiline));
    edit(&mut session, Edit::Flag(Flag::IgnoreCase));
    assert_eq!(session.flags.text(), "gim");
    edit(&mut session, Edit::Flag(Flag::Global));
    assert_eq!(session.flags.text(), "im");
    assert!(!session.flags.has(Flag::Global) && session.flags.has(Flag::IgnoreCase));
    edit(&mut session, Edit::Flag(Flag::IgnoreCase));
    edit(&mut session, Edit::Flag(Flag::Multiline));
    assert_eq!(session.flags.text(), "");
    assert_ne!(session.flags, Flags::default());
}

/// Only the empty string is empty (#885): `main`'s `isEmpty` trimmed both
/// fields, so a pattern of one space, or text of spaces, never ran.
#[test]
fn an_empty_pattern_or_text_runs_nothing_and_clears() {
    let mut session = showing();
    assert_eq!(pattern(&mut session, ""), None);
    assert!(session.found.is_none() && !session.pending);
    let mut session = showing();
    assert_eq!(text(&mut session, ""), None);
    assert!(session.found.is_none() && !session.pending);
}

#[test]
fn a_pattern_of_whitespace_runs() {
    for blank in [" ", " \t\n", "\u{feff}\u{a0}\u{3000}", "\u{85}"] {
        let mut session = Session::default();
        text(&mut session, "a b");
        assert!(pattern(&mut session, blank).is_some(), "{blank:?}");
        assert!(session.pending, "{blank:?}");
    }
}

#[test]
fn a_text_of_whitespace_runs() {
    for blank in [" ", "\n\n", " \t\n", "\u{feff}\u{a0}\u{3000}"] {
        let mut session = Session::default();
        pattern(&mut session, "\\s+");
        assert!(text(&mut session, blank).is_some(), "{blank:?}");
        assert!(session.pending, "{blank:?}");
    }
}

/// A run for whitespace is a result like any other: the matches it finds are
/// drawn, and the next edit to an empty field takes them down.
#[test]
fn whitespace_matches_are_kept_until_a_field_is_emptied() {
    let mut session = Session::default();
    pattern(&mut session, " ");
    let ticket = text(&mut session, "a b").unwrap();
    session.finish(ticket, Some(Ok(answer(" "))));
    assert!(session.found.is_some() && !session.pending);
    assert_eq!(text(&mut session, ""), None);
    assert!(session.found.is_none() && session.error.is_none());
}

#[test]
fn the_last_matches_stay_up_while_the_next_run_is_on_its_way() {
    let mut session = showing();
    assert!(pattern(&mut session, "b").is_some());
    assert!(session.pending);
    let found = session.found.clone().unwrap();
    assert!(found.capped);
    assert_eq!(found.copy, "Match 1: \"a\" at index 0");
    assert_eq!(found.segments.len(), 2);
}

#[test]
fn an_error_takes_the_matches_down_and_stays_until_a_run_succeeds() {
    let mut session = showing();
    let ticket = pattern(&mut session, "(").unwrap();
    session.finish(ticket, Some(Err("Unterminated group".to_owned())));
    assert!(session.found.is_none() && !session.pending);

    let ticket = pattern(&mut session, "b").unwrap();
    assert_eq!(session.error.as_deref(), Some("Unterminated group"));
    session.finish(ticket, Some(Ok(answer("b"))));
    assert!(session.error.is_none() && session.found.is_some());

    let ticket = pattern(&mut session, "(").unwrap();
    session.finish(ticket, Some(Err("Unterminated group".to_owned())));
    pattern(&mut session, "");
    assert!(session.error.is_none());
}

#[test]
fn a_run_for_an_earlier_edit_is_dropped() {
    let mut session = Session::default();
    text(&mut session, "ab");
    let first = pattern(&mut session, "a").unwrap();
    let second = pattern(&mut session, "b").unwrap();
    assert!(!session.is_latest(first) && session.is_latest(second));
    session.finish(first, Some(Ok(answer("a"))));
    assert!(session.found.is_none() && session.pending);
}

#[test]
fn a_stopped_run_says_nothing() {
    let mut session = showing();
    let ticket = pattern(&mut session, "b").unwrap();
    session.finish(ticket, None);
    assert!(!session.pending && session.error.is_none() && session.found.is_some());
}

#[test]
fn show_more_adds_a_page_and_a_new_result_starts_at_one_again() {
    let mut session = showing();
    session.show_more();
    session.show_more();
    assert_eq!(session.limit, 3 * PAGE_SIZE);
    let ticket = pattern(&mut session, "b").unwrap();
    assert_eq!(session.limit, 3 * PAGE_SIZE);
    session.finish(ticket, Some(Ok(answer("b"))));
    assert_eq!(session.limit, PAGE_SIZE);
}
