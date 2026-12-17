//! What a key does to a menu. Pure: the component turns a keyboard event into
//! a [`ListKey`], asks here and acts on the answer.

use std::time::Duration;

use crate::primitives::list_keys::{Candidate, ListKey, Typeahead};

/// What a key does to the closed trigger.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum OnTrigger {
    /// Nothing: the key is the browser's.
    Ignore,
    /// Open the menu, with its first item highlighted.
    Open,
    /// The key is handled and changes nothing, so the browser must not act on it.
    Hold,
}

/// What a key does to the open menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum OnMenu {
    /// Nothing: the key is the browser's.
    Ignore,
    /// The key is handled and changes nothing, so the browser must not act on it.
    Hold,
    /// Move to this item.
    Highlight(usize),
    /// Pick this item, then close.
    Select(usize),
    /// Close without picking.
    Close,
}

/// Enter, Space and the down arrow open the menu. The up arrow does not, as on
/// `main`. A held Enter or Space repeating on the trigger (a pick has just given
/// it focus back) is not a second press, and does not open it again.
pub(super) fn on_trigger(key: ListKey, repeat: bool) -> OnTrigger {
    match key {
        ListKey::Enter | ListKey::Space if repeat => OnTrigger::Hold,
        ListKey::Enter | ListKey::Space | ListKey::ArrowDown => OnTrigger::Open,
        _ => OnTrigger::Ignore,
    }
}

/// The key in the open menu, with `highlighted` the item that has focus, or
/// `None` while focus is on the menu itself. `shift` is held, and `repeat` is
/// set for a key the keyboard is repeating because it is held down.
pub(super) fn on_menu(
    key: ListKey,
    shift: bool,
    repeat: bool,
    items: &[impl Candidate],
    highlighted: Option<usize>,
    typeahead: &mut Typeahead,
    now: Duration,
) -> OnMenu {
    // Escape and Tab are the menu's even when it has no item.
    match key {
        ListKey::Escape => return OnMenu::Close,
        ListKey::Tab => return OnMenu::Hold,
        _ => {}
    }
    let Some(last) = items.len().checked_sub(1) else {
        return OnMenu::Ignore;
    };
    match key {
        // The keys that move are not the menu's with Shift held, as in Radix.
        ListKey::ArrowDown
        | ListKey::ArrowUp
        | ListKey::Home
        | ListKey::End
        | ListKey::PageUp
        | ListKey::PageDown
            if shift =>
        {
            OnMenu::Ignore
        }
        ListKey::ArrowDown => OnMenu::Highlight(highlighted.map_or(0, |at| (at + 1).min(last))),
        ListKey::ArrowUp => {
            OnMenu::Highlight(highlighted.map_or(last, |at| at.min(items.len()).saturating_sub(1)))
        }
        ListKey::Home | ListKey::PageUp => OnMenu::Highlight(0),
        ListKey::End | ListKey::PageDown => OnMenu::Highlight(last),
        // A space in a search is part of it. With no item highlighted it is
        // never a pick.
        ListKey::Space if typeahead.is_typing(now) || highlighted.is_none() => {
            search(' ', items, highlighted, typeahead, now)
        }
        // The press that opened the menu may still be held: it picks nothing.
        ListKey::Enter | ListKey::Space if repeat => OnMenu::Hold,
        ListKey::Enter | ListKey::Space => highlighted.map_or(OnMenu::Ignore, OnMenu::Select),
        ListKey::Letter(letter) => search(letter, items, highlighted, typeahead, now),
        ListKey::Escape | ListKey::Tab => OnMenu::Ignore,
    }
}

fn search(
    letter: char,
    items: &[impl Candidate],
    highlighted: Option<usize>,
    typeahead: &mut Typeahead,
    now: Duration,
) -> OnMenu {
    typeahead.push(letter, now);
    typeahead
        .find(items, highlighted)
        .map_or(OnMenu::Hold, OnMenu::Highlight)
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: Duration = Duration::from_secs(10);

    struct Item(&'static str);

    impl Candidate for Item {
        fn label(&self) -> &str {
            self.0
        }
    }

    fn items() -> Vec<Item> {
        ["Export SQL", "Export Mermaid", "Export TS", "Export JSON"]
            .map(Item)
            .into()
    }

    fn press(key: ListKey, highlighted: Option<usize>) -> OnMenu {
        on_menu(
            key,
            false,
            false,
            &items(),
            highlighted,
            &mut Typeahead::default(),
            NOW,
        )
    }

    #[test]
    fn enter_space_and_the_down_arrow_open_the_menu_and_the_up_arrow_does_not() {
        for key in [ListKey::Enter, ListKey::Space, ListKey::ArrowDown] {
            assert_eq!(on_trigger(key, false), OnTrigger::Open);
        }
        for key in [
            ListKey::ArrowUp,
            ListKey::Escape,
            ListKey::Tab,
            ListKey::Home,
            ListKey::End,
            ListKey::Letter('e'),
        ] {
            assert_eq!(on_trigger(key, false), OnTrigger::Ignore, "{key:?}");
        }
    }

    #[test]
    fn a_held_enter_or_space_on_the_trigger_does_not_open_it_again() {
        for key in [ListKey::Enter, ListKey::Space] {
            assert_eq!(on_trigger(key, true), OnTrigger::Hold, "{key:?}");
        }
        assert_eq!(on_trigger(ListKey::ArrowDown, true), OnTrigger::Open);
    }

    #[test]
    fn arrows_move_one_item_and_stop_at_the_ends() {
        assert_eq!(press(ListKey::ArrowDown, Some(0)), OnMenu::Highlight(1));
        assert_eq!(press(ListKey::ArrowUp, Some(2)), OnMenu::Highlight(1));
        assert_eq!(press(ListKey::ArrowUp, Some(0)), OnMenu::Highlight(0));
        assert_eq!(press(ListKey::ArrowDown, Some(3)), OnMenu::Highlight(3));
    }

    #[test]
    fn home_and_end_go_to_the_first_and_last_items() {
        assert_eq!(press(ListKey::Home, Some(2)), OnMenu::Highlight(0));
        assert_eq!(press(ListKey::PageUp, Some(2)), OnMenu::Highlight(0));
        assert_eq!(press(ListKey::End, Some(1)), OnMenu::Highlight(3));
        assert_eq!(press(ListKey::PageDown, Some(1)), OnMenu::Highlight(3));
    }

    #[test]
    fn with_focus_on_the_menu_down_home_and_page_up_go_first_and_the_others_last() {
        for key in [ListKey::ArrowDown, ListKey::Home, ListKey::PageUp] {
            assert_eq!(press(key, None), OnMenu::Highlight(0), "{key:?}");
        }
        for key in [ListKey::ArrowUp, ListKey::End, ListKey::PageDown] {
            assert_eq!(press(key, None), OnMenu::Highlight(3), "{key:?}");
        }
    }

    #[test]
    fn a_highlight_past_the_end_after_the_items_shrank_does_not_panic() {
        assert_eq!(press(ListKey::ArrowDown, Some(9)), OnMenu::Highlight(3));
        assert_eq!(press(ListKey::ArrowUp, Some(9)), OnMenu::Highlight(3));
    }

    #[test]
    fn the_moving_keys_are_not_the_menus_with_shift_held() {
        for key in [
            ListKey::ArrowDown,
            ListKey::ArrowUp,
            ListKey::Home,
            ListKey::End,
            ListKey::PageUp,
            ListKey::PageDown,
        ] {
            let moved = on_menu(
                key,
                true,
                false,
                &items(),
                Some(1),
                &mut Typeahead::default(),
                NOW,
            );
            assert_eq!(moved, OnMenu::Ignore, "{key:?}");
        }
        // Shift is how a capital letter is typed, and Shift+Tab is a Tab.
        let capital = on_menu(
            ListKey::Letter('E'),
            true,
            false,
            &items(),
            Some(0),
            &mut Typeahead::default(),
            NOW,
        );
        assert_eq!(capital, OnMenu::Highlight(1));
        let back = on_menu(
            ListKey::Tab,
            true,
            false,
            &items(),
            Some(1),
            &mut Typeahead::default(),
            NOW,
        );
        assert_eq!(back, OnMenu::Hold);
    }

    #[test]
    fn enter_and_space_pick_the_highlighted_item_and_nothing_with_none() {
        assert_eq!(press(ListKey::Enter, Some(2)), OnMenu::Select(2));
        assert_eq!(press(ListKey::Space, Some(2)), OnMenu::Select(2));
        assert_eq!(press(ListKey::Enter, None), OnMenu::Ignore);
        assert_eq!(
            press(ListKey::Space, None),
            OnMenu::Hold,
            "a space is a search for one that starts with a space"
        );
    }

    #[test]
    fn a_held_enter_or_space_is_not_a_pick() {
        for key in [ListKey::Enter, ListKey::Space] {
            let held = on_menu(
                key,
                false,
                true,
                &items(),
                Some(0),
                &mut Typeahead::default(),
                NOW,
            );
            assert_eq!(held, OnMenu::Hold, "{key:?}");
        }
    }

    #[test]
    fn escape_closes_and_tab_is_held_with_or_without_items() {
        assert_eq!(press(ListKey::Escape, Some(1)), OnMenu::Close);
        assert_eq!(press(ListKey::Tab, Some(1)), OnMenu::Hold);
        assert_eq!(press(ListKey::Escape, None), OnMenu::Close);
        let mut typeahead = Typeahead::default();
        let none: [Item; 0] = [];
        assert_eq!(
            on_menu(
                ListKey::Escape,
                false,
                false,
                &none,
                None,
                &mut typeahead,
                NOW
            ),
            OnMenu::Close
        );
        assert_eq!(
            on_menu(ListKey::Tab, false, false, &none, None, &mut typeahead, NOW),
            OnMenu::Hold
        );
        assert_eq!(
            on_menu(
                ListKey::ArrowDown,
                false,
                false,
                &none,
                None,
                &mut typeahead,
                NOW
            ),
            OnMenu::Ignore,
            "no item to go to, and no panic"
        );
    }

    #[test]
    fn a_letter_goes_to_the_next_item_that_starts_with_it() {
        // Every label starts with "e": a single letter skips the item that has focus.
        assert_eq!(press(ListKey::Letter('e'), Some(0)), OnMenu::Highlight(1));
        assert_eq!(press(ListKey::Letter('e'), Some(3)), OnMenu::Highlight(0));
        assert_eq!(press(ListKey::Letter('z'), Some(0)), OnMenu::Hold);
    }

    #[test]
    fn with_focus_on_the_menu_a_search_starts_at_the_first_item() {
        assert_eq!(press(ListKey::Letter('e'), None), OnMenu::Highlight(0));
    }

    #[test]
    fn a_space_in_a_running_search_is_part_of_it_and_never_a_pick() {
        let items = items();
        let mut typeahead = Typeahead::default();
        let mut at = |key, millis: u64, highlighted| {
            on_menu(
                key,
                false,
                false,
                &items,
                highlighted,
                &mut typeahead,
                NOW + Duration::from_millis(millis),
            )
        };
        let mut highlighted = Some(0);
        for (n, letter) in "export".chars().enumerate() {
            if let OnMenu::Highlight(to) = at(ListKey::Letter(letter), n as u64 * 100, highlighted)
            {
                highlighted = Some(to);
            }
        }
        assert_eq!(
            at(ListKey::Space, 700, highlighted),
            OnMenu::Hold,
            "a space in the search: not a pick"
        );
        assert_eq!(
            at(ListKey::Letter('t'), 800, highlighted),
            OnMenu::Highlight(2),
            "\"export t\" is Export TS"
        );
        assert_eq!(
            at(ListKey::Space, 3000, Some(2)),
            OnMenu::Select(2),
            "a pause later it is a pick"
        );
    }
}
