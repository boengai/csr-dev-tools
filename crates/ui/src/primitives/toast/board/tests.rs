use std::time::Duration;

use super::*;

mod announce;
mod pause;
mod pointer;

const MS: fn(u64) -> Duration = Duration::from_millis;

/// The messages on screen, newest first, and whether each is leaving.
fn shown(board: &Board) -> Vec<(&str, bool)> {
    board
        .newest_first()
        .map(|toast| (toast.message.as_str(), toast.leaving))
        .collect()
}

/// The one wait of a kind for the toast showing `message`.
fn wait(board: &Board, message: &str, what: WaitFor) -> Option<Wait> {
    let id = board
        .newest_first()
        .find(|toast| toast.message == message)?
        .id;
    board
        .waits()
        .into_iter()
        .find(|wait| wait.id == id && wait.what == what)
}

fn delay(board: &Board, message: &str, what: WaitFor) -> Option<Duration> {
    wait(board, message, what).map(|wait| wait.delay)
}

/// What a toast has left of its time on screen, if it is running.
fn lifetime_left(board: &Board, message: &str) -> Option<Duration> {
    delay(board, message, WaitFor::Lifetime)
}

#[track_caller]
fn elapse(board: &mut Board, message: &str, what: WaitFor) {
    let wait = wait(board, message, what).expect("nothing is waiting for that");
    board.elapsed(wait);
}

#[test]
fn a_success_toast_stays_a_second_and_a_half_and_an_error_toast_three() {
    let mut board = Board::default();
    board.push(Kind::Success, "Copied to clipboard".into(), MS(0));
    board.push(Kind::Error, "Failed to read file".into(), MS(0));

    let lasts = |message| delay(&board, message, WaitFor::Lifetime);
    assert_eq!(lasts("Copied to clipboard"), Some(MS(1500)));
    assert_eq!(lasts("Failed to read file"), Some(MS(3000)));
}

#[test]
fn a_toast_whose_time_is_up_leaves_and_is_removed_after_its_exit() {
    let mut board = Board::default();
    board.push(Kind::Success, "first".into(), MS(0));
    board.push(Kind::Success, "second".into(), MS(0));
    assert_eq!(shown(&board), [("second", false), ("first", false)]);

    elapse(&mut board, "first", WaitFor::Lifetime);
    assert_eq!(shown(&board), [("second", false), ("first", true)]);
    assert_eq!(wait(&board, "first", WaitFor::Lifetime), None);
    assert_eq!(delay(&board, "first", WaitFor::Exit), Some(MS(200)));

    elapse(&mut board, "first", WaitFor::Exit);
    assert_eq!(shown(&board), [("second", false)]);
}

#[test]
fn while_focus_is_in_the_region_no_toast_expires_and_each_goes_on_after() {
    let mut board = Board::default();
    board.push(Kind::Success, "one".into(), MS(0));
    let before = wait(&board, "one", WaitFor::Lifetime).expect("showing");

    board.focus_changed(true, MS(500));
    assert_eq!(wait(&board, "one", WaitFor::Lifetime), None);
    board.elapsed(before);
    assert_eq!(
        shown(&board),
        [("one", false)],
        "a timer that lost the race"
    );

    board.push(Kind::Error, "two".into(), MS(600));
    assert_eq!(wait(&board, "two", WaitFor::Lifetime), None);

    board.focus_changed(false, MS(9000));
    assert_eq!(delay(&board, "one", WaitFor::Lifetime), Some(MS(1000)));
    assert_eq!(delay(&board, "two", WaitFor::Lifetime), Some(MS(3000)));
}

/// Focus moving from one toast to the next leaves the region and comes back
/// with no time between: each toast keeps what it had left.
#[test]
fn focus_that_comes_and_goes_at_once_takes_no_time_off() {
    let mut board = Board::default();
    board.push(Kind::Success, "one".into(), MS(0));

    board.focus_changed(true, MS(400));
    board.focus_changed(false, MS(400));
    board.focus_changed(true, MS(400));
    board.focus_changed(false, MS(400));
    assert_eq!(delay(&board, "one", WaitFor::Lifetime), Some(MS(1100)));
}

#[test]
fn a_dismissed_toast_leaves_even_while_focus_holds_the_others() {
    let mut board = Board::default();
    board.push(Kind::Success, "one".into(), MS(0));
    board.push(Kind::Success, "two".into(), MS(0));
    board.focus_changed(true, MS(0));

    let id = board.newest_first().next().expect("two toasts").id;
    board.dismiss(id);
    assert_eq!(shown(&board), [("two", true), ("one", false)]);
    elapse(&mut board, "two", WaitFor::Exit);
    assert_eq!(shown(&board), [("one", false)]);
}

fn hosts() -> (Host, Host, ModalId, ModalId) {
    let (outer, inner) = (ModalId::new(), ModalId::new());
    (Host::Modal(outer), Host::Modal(inner), outer, inner)
}

#[test]
fn the_list_is_drawn_by_the_topmost_modal_and_by_the_page_when_none_is_open() {
    let (in_outer, in_inner, outer, inner) = hosts();
    let mut board = Board::default();
    assert_eq!(board.host(), Host::Page);

    board.modal_shown(outer, MS(0));
    assert_eq!(board.host(), in_outer);
    board.modal_shown(inner, MS(0));
    assert_eq!(board.host(), in_inner);

    board.modal_gone(inner, MS(0));
    assert_eq!(board.host(), in_outer);
    board.modal_shown(inner, MS(0));
    board.modal_gone(outer, MS(0));
    assert_eq!(board.host(), in_inner, "closed from under the top one");
    board.modal_gone(inner, MS(0));
    assert_eq!(board.host(), Host::Page);
    board.modal_gone(inner, MS(0));
    assert_eq!(board.host(), Host::Page, "its unmount, after its close");
}

#[test]
fn a_toast_that_moves_keeps_its_time_and_does_not_enter_again() {
    let (_, _, modal, _) = hosts();
    let mut board = Board::default();
    board.push(Kind::Success, "old".into(), MS(0));
    let before = wait(&board, "old", WaitFor::Lifetime);
    assert!(!board.newest_first().any(|toast| toast.moved));

    board.modal_shown(modal, MS(0));
    board.push(Kind::Success, "new".into(), MS(0));

    assert_eq!(wait(&board, "old", WaitFor::Lifetime), before);
    let moved: Vec<_> = board.newest_first().map(|toast| toast.moved).collect();
    assert_eq!(moved, [false, true]);
}

#[test]
fn a_toast_on_its_way_out_does_not_move() {
    let (_, _, modal, _) = hosts();
    let mut board = Board::default();
    board.push(Kind::Success, "going".into(), MS(0));
    board.push(Kind::Success, "staying".into(), MS(0));
    elapse(&mut board, "going", WaitFor::Lifetime);

    board.modal_shown(modal, MS(0));
    assert_eq!(shown(&board), [("staying", false)]);
}

#[test]
fn a_move_forgets_focus_since_the_focused_node_is_gone() {
    let (_, _, modal, _) = hosts();
    let mut board = Board::default();
    board.push(Kind::Success, "one".into(), MS(0));
    board.modal_shown(modal, MS(0));
    board.focus_changed(true, MS(0));

    board.modal_gone(modal, MS(0));
    assert!(wait(&board, "one", WaitFor::Lifetime).is_some());
}

#[test]
fn a_modal_under_the_top_one_going_moves_nothing() {
    let (_, _, outer, inner) = hosts();
    let mut board = Board::default();
    board.modal_shown(outer, MS(0));
    board.modal_shown(inner, MS(0));
    board.push(Kind::Success, "one".into(), MS(0));
    board.focus_changed(true, MS(0));

    board.modal_gone(outer, MS(0));
    assert_eq!(
        wait(&board, "one", WaitFor::Lifetime),
        None,
        "still focused"
    );
    assert!(!board.newest_first().any(|toast| toast.moved));
}

/// As `main`'s spec has it: two in one tick are two toasts on screen.
#[test]
fn toasts_pushed_in_one_tick_have_keys_of_their_own() {
    let mut board = Board::default();
    board.push(Kind::Success, "one".into(), MS(0));
    board.push(Kind::Success, "two".into(), MS(0));
    let keys: Vec<_> = board.newest_first().map(|toast| toast.id.key()).collect();
    assert_ne!(keys[0], keys[1]);
}
