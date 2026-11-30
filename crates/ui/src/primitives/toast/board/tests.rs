use std::time::Duration;

use super::*;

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

#[track_caller]
fn elapse(board: &mut Board, message: &str, what: WaitFor) {
    let wait = wait(board, message, what).expect("nothing is waiting for that");
    board.elapsed(wait);
}

#[test]
fn a_success_toast_stays_a_second_and_a_half_and_an_error_toast_three() {
    let mut board = Board::default();
    board.push(Kind::Success, "Copied to clipboard".into());
    board.push(Kind::Error, "Failed to read file".into());

    let lasts = |message| delay(&board, message, WaitFor::Lifetime);
    assert_eq!(lasts("Copied to clipboard"), Some(MS(1500)));
    assert_eq!(lasts("Failed to read file"), Some(MS(3000)));
}

#[test]
fn a_toast_whose_time_is_up_leaves_and_is_removed_after_its_exit() {
    let mut board = Board::default();
    board.push(Kind::Success, "first".into());
    board.push(Kind::Success, "second".into());
    assert_eq!(shown(&board), [("second", false), ("first", false)]);

    elapse(&mut board, "first", WaitFor::Lifetime);
    assert_eq!(shown(&board), [("second", false), ("first", true)]);
    assert_eq!(wait(&board, "first", WaitFor::Lifetime), None);
    assert_eq!(delay(&board, "first", WaitFor::Exit), Some(MS(200)));

    elapse(&mut board, "first", WaitFor::Exit);
    assert_eq!(shown(&board), [("second", false)]);
}

#[test]
fn while_focus_is_in_the_region_no_toast_expires_and_each_starts_again_after() {
    let mut board = Board::default();
    board.push(Kind::Success, "one".into());
    let before = wait(&board, "one", WaitFor::Lifetime).expect("showing");

    board.focus_changed(true);
    assert_eq!(wait(&board, "one", WaitFor::Lifetime), None);
    board.elapsed(before);
    assert_eq!(
        shown(&board),
        [("one", false)],
        "a timer that lost the race"
    );

    board.push(Kind::Error, "two".into());
    assert_eq!(wait(&board, "two", WaitFor::Lifetime), None);

    board.focus_changed(false);
    assert_eq!(delay(&board, "one", WaitFor::Lifetime), Some(MS(1500)));
    assert!(wait(&board, "two", WaitFor::Lifetime).is_some());
}

/// The view keeps a timer while its wait's key stays. Focus that comes and
/// goes in one task, with no render between, so keeps the timer running: the
/// toast keeps what was left, as on `main`. No timer can fire in between, since
/// the render runs in a microtask and drops the timer then.
#[test]
fn focus_that_comes_and_goes_before_a_render_keeps_the_wait() {
    let mut board = Board::default();
    board.push(Kind::Success, "one".into());
    let before = wait(&board, "one", WaitFor::Lifetime);

    board.focus_changed(true);
    board.focus_changed(false);
    assert_eq!(wait(&board, "one", WaitFor::Lifetime), before);
}

#[test]
fn a_dismissed_toast_leaves_even_while_focus_holds_the_others() {
    let mut board = Board::default();
    board.push(Kind::Success, "one".into());
    board.push(Kind::Success, "two".into());
    board.focus_changed(true);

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

    board.modal_shown(outer);
    assert_eq!(board.host(), in_outer);
    board.modal_shown(inner);
    assert_eq!(board.host(), in_inner);

    board.modal_gone(inner);
    assert_eq!(board.host(), in_outer);
    board.modal_shown(inner);
    board.modal_gone(outer);
    assert_eq!(board.host(), in_inner, "closed from under the top one");
    board.modal_gone(inner);
    assert_eq!(board.host(), Host::Page);
    board.modal_gone(inner);
    assert_eq!(board.host(), Host::Page, "its unmount, after its close");
}

#[test]
fn a_toast_that_moves_keeps_its_time_and_does_not_enter_again() {
    let (_, _, modal, _) = hosts();
    let mut board = Board::default();
    board.push(Kind::Success, "old".into());
    let before = wait(&board, "old", WaitFor::Lifetime);
    assert!(!board.newest_first().any(|toast| toast.moved));

    board.modal_shown(modal);
    board.push(Kind::Success, "new".into());

    assert_eq!(wait(&board, "old", WaitFor::Lifetime), before);
    let moved: Vec<_> = board.newest_first().map(|toast| toast.moved).collect();
    assert_eq!(moved, [false, true]);
}

#[test]
fn a_toast_on_its_way_out_does_not_move() {
    let (_, _, modal, _) = hosts();
    let mut board = Board::default();
    board.push(Kind::Success, "going".into());
    board.push(Kind::Success, "staying".into());
    elapse(&mut board, "going", WaitFor::Lifetime);

    board.modal_shown(modal);
    assert_eq!(shown(&board), [("staying", false)]);
}

#[test]
fn a_move_forgets_focus_since_the_focused_node_is_gone() {
    let (_, _, modal, _) = hosts();
    let mut board = Board::default();
    board.push(Kind::Success, "one".into());
    board.modal_shown(modal);
    board.focus_changed(true);

    board.modal_gone(modal);
    assert!(wait(&board, "one", WaitFor::Lifetime).is_some());
}

#[test]
fn a_modal_under_the_top_one_going_moves_nothing() {
    let (_, _, outer, inner) = hosts();
    let mut board = Board::default();
    board.modal_shown(outer);
    board.modal_shown(inner);
    board.push(Kind::Success, "one".into());
    board.focus_changed(true);

    board.modal_gone(outer);
    assert_eq!(
        wait(&board, "one", WaitFor::Lifetime),
        None,
        "still focused"
    );
    assert!(!board.newest_first().any(|toast| toast.moved));
}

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
    board.push(Kind::Success, "Copied to clipboard".into());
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
    board.focus_changed(true);
    board.push(Kind::Success, "one".into());
    elapse(&mut board, "one", WaitFor::Speak);
    elapse(&mut board, "one", WaitFor::Silence);
    assert_eq!(announced(&board), Vec::<String>::new());
}

#[test]
fn a_toast_that_moves_before_it_is_announced_is_announced_in_the_new_host() {
    let (_, _, modal, _) = hosts();
    let mut board = Board::default();
    board.push(Kind::Success, "one".into());
    let in_page = wait(&board, "one", WaitFor::Speak).expect("waiting");
    let page_silence = wait(&board, "one", WaitFor::Silence).expect("live");

    board.modal_shown(modal);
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
    board.push(Kind::Success, "one".into());
    let first_silence = wait(&board, "one", WaitFor::Silence).expect("live");
    for _ in 0..12 {
        board.modal_shown(modal);
        board.modal_gone(modal);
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
    board.push(Kind::Success, "one".into());
    elapse(&mut board, "one", WaitFor::Speak);

    board.modal_shown(modal);
    assert_eq!(announced(&board), Vec::<String>::new());
    assert_eq!(wait(&board, "one", WaitFor::Speak), None);
    assert_eq!(wait(&board, "one", WaitFor::Silence), None);
    board.modal_gone(modal);
    assert_eq!(announced(&board), Vec::<String>::new());
}

/// As `main`'s spec has it: two in one tick are two toasts on screen.
#[test]
fn toasts_pushed_in_one_tick_have_keys_of_their_own() {
    let mut board = Board::default();
    board.push(Kind::Success, "one".into());
    board.push(Kind::Success, "two".into());
    let keys: Vec<_> = board.newest_first().map(|toast| toast.id.key()).collect();
    assert_ne!(keys[0], keys[1]);
}
