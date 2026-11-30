//! Pausing and resuming: focus in the region and the window's own focus share
//! one pause, as on `main`, and a resumed toast keeps the time it had left.
//! The readings are made up: what the page's clock would say at each event.

use super::*;

fn lifetime_left(board: &Board, message: &str) -> Option<Duration> {
    delay(board, message, WaitFor::Lifetime)
}

/// `main`'s measurements (#356): a 3 s toast with the window blurred from
/// 500 ms to 3500 ms goes at about 6.2 s, its 3 s pause added.
#[test]
fn window_blur_pauses_every_toast_and_window_focus_resumes_each_with_the_time_it_had_left() {
    let mut board = Board::default();
    board.push(Kind::Error, "error".into(), MS(0));
    board.push(Kind::Success, "success".into(), MS(200));

    board.window_blurred(MS(500));
    assert_eq!(lifetime_left(&board, "error"), None);
    assert_eq!(lifetime_left(&board, "success"), None);

    board.window_focused(MS(3500));
    assert_eq!(lifetime_left(&board, "error"), Some(MS(2500)));
    assert_eq!(lifetime_left(&board, "success"), Some(MS(1200)));
}

#[test]
fn a_second_window_blur_does_nothing() {
    let mut board = Board::default();
    board.push(Kind::Error, "error".into(), MS(0));

    board.window_blurred(MS(500));
    board.window_blurred(MS(1500));
    board.window_focused(MS(2500));
    assert_eq!(lifetime_left(&board, "error"), Some(MS(2500)));
}

#[test]
fn window_focus_without_a_pause_before_it_changes_nothing() {
    let mut board = Board::default();
    board.push(Kind::Error, "error".into(), MS(0));
    let before = wait(&board, "error", WaitFor::Lifetime);

    board.window_focused(MS(1000));
    assert_eq!(wait(&board, "error", WaitFor::Lifetime), before);
    board.window_blurred(MS(1500));
    board.window_focused(MS(1500));
    assert_eq!(
        lifetime_left(&board, "error"),
        Some(MS(1500)),
        "counted from the push, not from the window focus that paused nothing"
    );
}

/// A decided match with `main` (#356): window blur and focus share the pause
/// with focus in the region, so window focus restarts a toast that still has
/// focus.
#[test]
fn window_focus_resumes_the_timers_even_while_a_toast_has_focus() {
    let mut board = Board::default();
    board.push(Kind::Error, "error".into(), MS(0));
    board.focus_changed(true, MS(200));

    board.window_blurred(MS(500));
    board.window_focused(MS(700));
    assert_eq!(lifetime_left(&board, "error"), Some(MS(2800)));
}

#[test]
fn a_toast_paused_by_focus_resumes_with_the_time_it_had_left() {
    let mut board = Board::default();
    board.push(Kind::Error, "error".into(), MS(0));

    board.focus_changed(true, MS(1000));
    board.focus_changed(false, MS(5000));
    assert_eq!(lifetime_left(&board, "error"), Some(MS(2000)));
}

#[test]
fn a_toast_shown_while_paused_starts_with_its_whole_time_on_resume() {
    let mut board = Board::default();
    board.push(Kind::Success, "first".into(), MS(0));
    board.window_blurred(MS(100));
    board.push(Kind::Error, "error".into(), MS(400));
    assert_eq!(lifetime_left(&board, "error"), None);

    board.window_focused(MS(900));
    assert_eq!(lifetime_left(&board, "error"), Some(MS(3000)));
}

/// As on `main`, whose listeners are there only while a toast shows: a toast
/// shown after the window lost focus is not paused.
#[test]
fn a_window_blur_with_no_toast_showing_is_ignored() {
    let mut board = Board::default();
    board.window_blurred(MS(0));
    board.push(Kind::Error, "error".into(), MS(100));
    assert_eq!(lifetime_left(&board, "error"), Some(MS(3000)));
}

/// On `main` a window focus with no toast showing is not heard, so a pause
/// from a blur during the last toast's exit outlives it, and the next toast
/// never goes. Here the window focus is heard.
#[test]
fn a_window_pause_ends_on_window_focus_even_once_the_toasts_are_gone() {
    let mut board = Board::default();
    board.push(Kind::Success, "going".into(), MS(0));
    elapse(&mut board, "going", WaitFor::Lifetime);
    board.window_blurred(MS(1600));
    elapse(&mut board, "going", WaitFor::Exit);
    assert_eq!(shown(&board), []);

    board.window_focused(MS(5000));
    board.push(Kind::Error, "error".into(), MS(6000));
    assert_eq!(lifetime_left(&board, "error"), Some(MS(3000)));
}

#[test]
fn a_resumed_toast_is_a_new_wait_and_its_old_timer_does_nothing() {
    let mut board = Board::default();
    board.push(Kind::Error, "error".into(), MS(0));
    let before = wait(&board, "error", WaitFor::Lifetime).expect("showing");

    board.window_blurred(MS(500));
    board.window_focused(MS(600));
    let after = wait(&board, "error", WaitFor::Lifetime).expect("resumed");
    assert_ne!(before.key(), after.key(), "the view starts a new timer");

    board.elapsed(before);
    assert_eq!(shown(&board), [("error", false)]);
    board.elapsed(after);
    assert_eq!(shown(&board), [("error", true)]);
}

#[test]
fn a_timer_that_fires_while_paused_does_nothing() {
    let mut board = Board::default();
    board.push(Kind::Success, "one".into(), MS(0));
    let running = wait(&board, "one", WaitFor::Lifetime).expect("showing");

    board.window_blurred(MS(1000));
    board.elapsed(running);
    assert_eq!(shown(&board), [("one", false)]);
}

/// `main`'s timer never fires with exactly nothing left. Here it goes at once.
#[test]
fn a_pause_after_the_time_is_up_leaves_nothing_and_the_toast_goes_at_once() {
    let mut board = Board::default();
    board.push(Kind::Success, "late".into(), MS(0));

    board.window_blurred(MS(1700));
    board.window_focused(MS(2000));
    assert_eq!(lifetime_left(&board, "late"), Some(Duration::ZERO));
    elapse(&mut board, "late", WaitFor::Lifetime);
    assert_eq!(shown(&board), [("late", true)]);
}

/// The host has no clock, so every reading there is zero: a reading before
/// the start takes nothing off.
#[test]
fn a_reading_before_the_start_takes_no_time_off() {
    let mut board = Board::default();
    board.push(Kind::Error, "error".into(), MS(1000));

    board.window_blurred(MS(0));
    board.window_focused(MS(0));
    assert_eq!(lifetime_left(&board, "error"), Some(MS(3000)));
}

#[test]
fn a_leaving_toast_finishes_its_exit_while_paused() {
    let mut board = Board::default();
    board.push(Kind::Success, "going".into(), MS(0));
    elapse(&mut board, "going", WaitFor::Lifetime);

    board.window_blurred(MS(1600));
    elapse(&mut board, "going", WaitFor::Exit);
    assert_eq!(shown(&board), []);
}

/// A move removes the old host's nodes, and with them the focus that paused
/// the toasts.
#[test]
fn a_move_resumes_a_toast_paused_by_focus_with_the_time_it_had_left() {
    let (_, _, modal, _) = hosts();
    let mut board = Board::default();
    board.push(Kind::Error, "error".into(), MS(0));
    board.focus_changed(true, MS(1000));

    board.modal_shown(modal, MS(4000));
    assert_eq!(lifetime_left(&board, "error"), Some(MS(2000)));
}

/// F8 can focus the list with no toast showing. As on `main`, which listens
/// for focus only while a toast shows, that pauses nothing.
#[test]
fn focus_in_the_region_with_no_toast_showing_pauses_nothing() {
    let mut board = Board::default();
    board.focus_changed(true, MS(0));
    board.push(Kind::Error, "error".into(), MS(100));
    assert_eq!(lifetime_left(&board, "error"), Some(MS(3000)));
}

#[test]
fn each_pause_takes_off_the_time_run_since_the_last_resume() {
    let mut board = Board::default();
    board.push(Kind::Error, "error".into(), MS(0));

    board.window_blurred(MS(500));
    board.window_focused(MS(1000));
    board.window_blurred(MS(1700));
    board.window_focused(MS(9000));
    assert_eq!(lifetime_left(&board, "error"), Some(MS(1800)));
}
