//! A pointer over the list: `main`'s measurement (#352) is that a toast in a
//! modal takes the pointer, and a pointer moving over it holds every toast for
//! as long as it stays. The readings are made up, as in `pause.rs`.

use super::*;

#[test]
fn a_pointer_on_the_list_holds_every_toast_until_it_leaves() {
    let mut board = Board::default();
    board.push(Kind::Error, "error".into(), MS(0));
    board.push(Kind::Success, "success".into(), MS(200));

    board.pointer_moved(MS(500));
    assert_eq!(lifetime_left(&board, "error"), None);
    assert_eq!(lifetime_left(&board, "success"), None);

    board.pointer_left(MS(3500));
    assert_eq!(lifetime_left(&board, "error"), Some(MS(2500)));
    assert_eq!(lifetime_left(&board, "success"), Some(MS(1200)));
}

/// As on `main`, whose pause is one flag: a second moving pointer changes
/// nothing until it leaves.
#[test]
fn a_second_pointer_move_does_nothing() {
    let mut board = Board::default();
    board.push(Kind::Error, "error".into(), MS(0));

    board.pointer_moved(MS(500));
    board.pointer_moved(MS(1500));
    board.pointer_left(MS(2500));
    assert_eq!(lifetime_left(&board, "error"), Some(MS(2500)));
}

/// As on `main`, whose pointer-leave resumes only when focus is outside the
/// region: a toast holding focus keeps every toast held while the pointer goes.
#[test]
fn a_pointer_leaving_does_not_resume_while_focus_is_in_the_region() {
    let mut board = Board::default();
    board.push(Kind::Error, "error".into(), MS(0));

    board.focus_changed(true, MS(200));
    board.pointer_moved(MS(400));
    board.pointer_left(MS(600));
    assert_eq!(lifetime_left(&board, "error"), None, "focus still holds it");

    board.focus_changed(false, MS(1000));
    assert_eq!(lifetime_left(&board, "error"), Some(MS(2800)));
}

/// As on `main`, whose window pause and region pause are one flag: a pointer
/// leaving resumes the timers even while the window has no focus.
#[test]
fn a_pointer_leaving_resumes_the_timers_even_while_the_window_has_no_focus() {
    let mut board = Board::default();
    board.push(Kind::Error, "error".into(), MS(0));

    board.window_blurred(MS(300));
    board.pointer_moved(MS(400));
    board.pointer_left(MS(500));
    assert_eq!(lifetime_left(&board, "error"), Some(MS(2700)));
}

/// As on `main`, whose listeners are there only while a toast shows: a pointer
/// over the empty list pauses nothing.
#[test]
fn a_pointer_over_the_list_with_no_toast_showing_pauses_nothing() {
    let mut board = Board::default();
    board.pointer_moved(MS(0));
    board.push(Kind::Error, "error".into(), MS(100));
    assert_eq!(lifetime_left(&board, "error"), Some(MS(3000)));
}

#[test]
fn a_pointer_leaving_without_a_pause_before_it_changes_nothing() {
    let mut board = Board::default();
    board.push(Kind::Error, "error".into(), MS(0));
    let before = wait(&board, "error", WaitFor::Lifetime);

    board.pointer_left(MS(1000));
    assert_eq!(wait(&board, "error", WaitFor::Lifetime), before);
    assert_eq!(lifetime_left(&board, "error"), Some(MS(3000)));
}

#[test]
fn a_pointer_resume_is_a_new_wait_and_its_old_timer_does_nothing() {
    let mut board = Board::default();
    board.push(Kind::Error, "error".into(), MS(0));
    let before = wait(&board, "error", WaitFor::Lifetime).expect("showing");

    board.pointer_moved(MS(300));
    board.pointer_left(MS(400));
    let after = wait(&board, "error", WaitFor::Lifetime).expect("resumed");
    assert_ne!(before.key(), after.key(), "the view starts a new timer");

    board.elapsed(before);
    assert_eq!(shown(&board), [("error", false)]);
    board.elapsed(after);
    assert_eq!(shown(&board), [("error", true)]);
}

#[test]
fn a_leaving_toast_finishes_its_exit_while_a_pointer_holds_it() {
    let mut board = Board::default();
    board.push(Kind::Success, "going".into(), MS(0));
    elapse(&mut board, "going", WaitFor::Lifetime);

    board.pointer_moved(MS(1600));
    elapse(&mut board, "going", WaitFor::Exit);
    assert_eq!(shown(&board), []);
}

/// A move removes the old host's nodes, and with them the focus that held the
/// toasts, so a pointer that leaves after it does not look for focus that is
/// gone.
#[test]
fn a_move_hands_the_pause_to_the_pointer_like_any_other() {
    let (_, _, modal, _) = hosts();
    let mut board = Board::default();
    board.push(Kind::Error, "error".into(), MS(0));
    board.focus_changed(true, MS(1000));

    board.modal_shown(modal, MS(2000));
    assert_eq!(lifetime_left(&board, "error"), Some(MS(2000)));

    board.pointer_moved(MS(2500));
    assert_eq!(lifetime_left(&board, "error"), None);
    board.pointer_left(MS(3000));
    assert_eq!(lifetime_left(&board, "error"), Some(MS(1500)));
}
