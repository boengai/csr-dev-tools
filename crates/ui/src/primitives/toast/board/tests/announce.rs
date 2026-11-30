//! How a toast is announced: its live node, and what a move does to it.

use super::*;

/// What each live node holds, newest first.
fn announced(board: &Board) -> Vec<String> {
    board
        .announcements()
        .map(|announcement| announcement.text)
        .collect()
}

#[test]
fn a_toast_is_announced_by_a_node_that_starts_empty_and_goes_after_a_second() {
    let mut board = Board::default();
    board.push(Kind::Success, "Copied to clipboard".into(), MS(0));
    assert_eq!(announced(&board), [""]);
    let lasts = |board: &Board, what| delay(board, "Copied to clipboard", what);
    assert_eq!(lasts(&board, WaitFor::Speak), Some(MS(100)));
    assert_eq!(lasts(&board, WaitFor::Silence), Some(MS(1000)));

    elapse(&mut board, "Copied to clipboard", WaitFor::Speak);
    assert_eq!(announced(&board), ["Notification Copied to clipboard"]);
    assert_eq!(lasts(&board, WaitFor::Speak), None);

    elapse(&mut board, "Copied to clipboard", WaitFor::Silence);
    assert_eq!(announced(&board), Vec::<String>::new());
    assert_eq!(lasts(&board, WaitFor::Silence), None);
    assert_eq!(shown(&board), [("Copied to clipboard", false)]);
}

#[test]
fn focus_does_not_hold_an_announcement_back() {
    let mut board = Board::default();
    board.focus_changed(true, MS(0));
    board.push(Kind::Success, "one".into(), MS(0));
    elapse(&mut board, "one", WaitFor::Speak);
    elapse(&mut board, "one", WaitFor::Silence);
    assert_eq!(announced(&board), Vec::<String>::new());
}

#[test]
fn a_toast_that_moves_before_it_is_announced_is_announced_in_the_new_host() {
    let (_, _, modal, _) = hosts();
    let mut board = Board::default();
    board.push(Kind::Success, "one".into(), MS(0));
    let in_page = wait(&board, "one", WaitFor::Speak).expect("waiting");
    let page_silence = wait(&board, "one", WaitFor::Silence).expect("live");

    board.modal_shown(modal, MS(0));
    assert_eq!(announced(&board), [""]);
    let in_modal = wait(&board, "one", WaitFor::Speak).expect("still waiting");
    assert_ne!(
        in_modal.key(),
        in_page.key(),
        "a new node gets its own time to be noticed before it is filled"
    );
    let modal_silence = wait(&board, "one", WaitFor::Silence).expect("live");
    assert_ne!(
        modal_silence.key(),
        page_silence.key(),
        "the new node stays its own second"
    );
    board.elapsed(in_page);
    board.elapsed(page_silence);
    assert_eq!(announced(&board), [""], "the old node's timers");
    board.elapsed(in_modal);
    assert_eq!(announced(&board), ["Notification one"]);
    board.elapsed(modal_silence);
    assert_eq!(announced(&board), Vec::<String>::new());
}

/// Each move gives a new node, so moves closer together than its 100 ms
/// cannot keep a toast unannounced past its first node's second.
#[test]
fn a_toast_that_keeps_moving_before_it_is_announced_is_announced_once_they_stop() {
    let (_, _, modal, _) = hosts();
    let mut board = Board::default();
    board.push(Kind::Success, "one".into(), MS(0));
    let first_silence = wait(&board, "one", WaitFor::Silence).expect("live");
    for _ in 0..12 {
        board.modal_shown(modal, MS(0));
        board.modal_gone(modal, MS(0));
    }
    board.elapsed(first_silence);
    assert_eq!(announced(&board), [""], "a timer from the first host");

    elapse(&mut board, "one", WaitFor::Speak);
    assert_eq!(announced(&board), ["Notification one"]);
}

#[test]
fn a_toast_that_moves_after_it_is_announced_is_not_announced_again() {
    let (_, _, modal, _) = hosts();
    let mut board = Board::default();
    board.push(Kind::Success, "one".into(), MS(0));
    elapse(&mut board, "one", WaitFor::Speak);

    board.modal_shown(modal, MS(0));
    assert_eq!(announced(&board), Vec::<String>::new());
    assert_eq!(wait(&board, "one", WaitFor::Speak), None);
    assert_eq!(wait(&board, "one", WaitFor::Silence), None);
    board.modal_gone(modal, MS(0));
    assert_eq!(announced(&board), Vec::<String>::new());
}
