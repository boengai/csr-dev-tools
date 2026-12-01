//! What a key does to a select. Pure: the component turns a keyboard event
//! into a [`Key`], asks here and acts on the answer.

use std::time::Duration;

use super::SelectOption;
use super::typeahead::Typeahead;

/// The keys a select answers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Key {
    ArrowDown,
    ArrowUp,
    End,
    Enter,
    Escape,
    Home,
    PageDown,
    PageUp,
    Space,
    Tab,
    /// A printable character: part of a search.
    Letter(char),
}

/// The option the list opens on: the selected one, or the first one that is
/// not disabled when the selection is disabled or there is none.
pub(super) fn opening_highlight(
    options: &[SelectOption],
    selected: Option<usize>,
) -> Option<usize> {
    selected
        .filter(|&index| options.get(index).is_some_and(|option| !option.disabled))
        .or_else(|| first_enabled(options))
}

/// What a key does to the closed select.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum OnTrigger {
    /// Nothing: the key is the browser's.
    Ignore,
    /// The key is handled and changes nothing, so the browser must not act on
    /// it: a space in a search would otherwise press the button.
    Hold,
    /// Open the list, with this option highlighted. `None` when every option
    /// is disabled.
    Open(Option<usize>),
    /// Pick this option without opening the list.
    Pick(usize),
}

/// What a key does to the open list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum OnList {
    /// Nothing: the key is the browser's.
    Ignore,
    /// The key is handled and changes nothing, so the browser must not act on it.
    Hold,
    /// Move to this option.
    Highlight(usize),
    /// Pick this option and close the list.
    Pick(usize),
    /// Close the list without picking.
    Close,
}

pub(super) fn first_enabled(options: &[SelectOption]) -> Option<usize> {
    options.iter().position(|option| !option.disabled)
}

fn last_enabled(options: &[SelectOption]) -> Option<usize> {
    options.iter().rposition(|option| !option.disabled)
}

fn next_enabled(options: &[SelectOption], from: usize) -> Option<usize> {
    (from.saturating_add(1)..options.len()).find(|&index| !options[index].disabled)
}

fn previous_enabled(options: &[SelectOption], from: usize) -> Option<usize> {
    (0..from.min(options.len()))
        .rev()
        .find(|&index| !options[index].disabled)
}

/// The key on the closed trigger. Enter, Space and the up and down arrows
/// open the list on the selected option, or on the first one. A letter picks
/// the option it finds, as on `main`.
pub(super) fn on_trigger(
    key: Key,
    options: &[SelectOption],
    selected: Option<usize>,
    typeahead: &mut Typeahead,
    now: Duration,
) -> OnTrigger {
    let (letter, nothing_found) = match key {
        Key::Space if typeahead.is_typing(now) => (' ', OnTrigger::Hold),
        Key::Letter(letter) => (letter, OnTrigger::Ignore),
        Key::Enter | Key::Space | Key::ArrowDown | Key::ArrowUp => {
            return OnTrigger::Open(opening_highlight(options, selected));
        }
        _ => return OnTrigger::Ignore,
    };
    typeahead.push(letter, now);
    typeahead
        .find(options, selected)
        .map_or(nothing_found, OnTrigger::Pick)
}

/// The key in the open list, with `highlighted` the option that has focus.
pub(super) fn on_list(
    key: Key,
    options: &[SelectOption],
    highlighted: usize,
    typeahead: &mut Typeahead,
    now: Duration,
) -> OnList {
    let to = |target: Option<usize>| OnList::Highlight(target.unwrap_or(highlighted));
    match key {
        Key::ArrowDown => to(next_enabled(options, highlighted)),
        Key::ArrowUp => to(previous_enabled(options, highlighted)),
        Key::Home | Key::PageUp => to(first_enabled(options)),
        Key::End | Key::PageDown => to(last_enabled(options)),
        Key::Escape => OnList::Close,
        // The list keeps Tab, as Radix does: focus stays on the option.
        Key::Tab => OnList::Hold,
        Key::Space if typeahead.is_typing(now) => search(' ', options, highlighted, typeahead, now),
        Key::Enter | Key::Space => OnList::Pick(highlighted),
        Key::Letter(letter) => search(letter, options, highlighted, typeahead, now),
    }
}

fn search(
    letter: char,
    options: &[SelectOption],
    highlighted: usize,
    typeahead: &mut Typeahead,
    now: Duration,
) -> OnList {
    typeahead.push(letter, now);
    typeahead
        .find(options, Some(highlighted))
        .map_or(OnList::Hold, OnList::Highlight)
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: Duration = Duration::from_secs(10);

    fn options() -> Vec<SelectOption> {
        let mut options: Vec<SelectOption> = ["HTML", "JavaScript", "JSON", "URL", "XML"]
            .iter()
            .map(|label| SelectOption::new(*label, *label))
            .collect();
        options[2].disabled = true;
        options
    }

    fn on_trigger_with(key: Key, selected: Option<usize>) -> OnTrigger {
        on_trigger(key, &options(), selected, &mut Typeahead::default(), NOW)
    }

    fn on_list_with(key: Key, highlighted: usize) -> OnList {
        on_list(key, &options(), highlighted, &mut Typeahead::default(), NOW)
    }

    #[test]
    fn the_four_opening_keys_open_the_list_on_the_selected_option() {
        for key in [Key::Enter, Key::Space, Key::ArrowDown, Key::ArrowUp] {
            assert_eq!(on_trigger_with(key, Some(3)), OnTrigger::Open(Some(3)));
        }
    }

    #[test]
    fn with_nothing_selected_the_list_opens_on_the_first_enabled_option() {
        assert_eq!(on_trigger_with(Key::Enter, None), OnTrigger::Open(Some(0)));
        let mut options = options();
        options[0].disabled = true;
        let mut typeahead = Typeahead::default();
        assert_eq!(
            on_trigger(Key::Enter, &options, None, &mut typeahead, NOW),
            OnTrigger::Open(Some(1))
        );
    }

    #[test]
    fn a_disabled_pick_opens_on_the_first_enabled_option() {
        // JSON, at 2, is disabled.
        assert_eq!(
            on_trigger_with(Key::Enter, Some(2)),
            OnTrigger::Open(Some(0))
        );
    }

    #[test]
    fn a_highlight_past_the_end_after_the_options_shrank_does_not_panic() {
        assert_eq!(on_list_with(Key::ArrowUp, 9), OnList::Highlight(4));
        assert_eq!(on_list_with(Key::ArrowDown, 9), OnList::Highlight(9));
    }

    #[test]
    fn a_list_with_nothing_to_pick_opens_with_nothing_highlighted() {
        let mut typeahead = Typeahead::default();
        assert_eq!(
            on_trigger(Key::Enter, &[], None, &mut typeahead, NOW),
            OnTrigger::Open(None)
        );
    }

    #[test]
    fn a_letter_on_the_closed_trigger_picks_the_match() {
        assert_eq!(
            on_trigger_with(Key::Letter('u'), Some(0)),
            OnTrigger::Pick(3)
        );
        assert_eq!(
            on_trigger_with(Key::Letter('z'), Some(0)),
            OnTrigger::Ignore
        );
    }

    #[test]
    fn a_space_in_a_running_search_is_part_of_it() {
        let options: Vec<SelectOption> = ["Lower case", "Upper case"]
            .iter()
            .map(|label| SelectOption::new(*label, *label))
            .collect();
        let mut typeahead = Typeahead::default();
        let mut press = |key, at: u64| {
            on_trigger(
                key,
                &options,
                Some(1),
                &mut typeahead,
                NOW + Duration::from_millis(at),
            )
        };
        for (at, letter) in "lower".chars().enumerate() {
            press(Key::Letter(letter), at as u64 * 100);
        }
        assert_eq!(
            press(Key::Space, 600),
            OnTrigger::Pick(0),
            "not an opening key"
        );
        assert_eq!(
            press(Key::Space, 2000),
            OnTrigger::Open(Some(1)),
            "a pause later it is one"
        );
    }

    #[test]
    fn other_keys_on_the_closed_trigger_are_the_browsers() {
        for key in [Key::Escape, Key::Tab, Key::Home, Key::End, Key::PageUp] {
            assert_eq!(on_trigger_with(key, Some(1)), OnTrigger::Ignore);
        }
    }

    #[test]
    fn arrows_move_one_enabled_option_and_stop_at_the_ends() {
        assert_eq!(
            on_list_with(Key::ArrowDown, 1),
            OnList::Highlight(3),
            "JSON is disabled"
        );
        assert_eq!(on_list_with(Key::ArrowUp, 3), OnList::Highlight(1));
        assert_eq!(on_list_with(Key::ArrowUp, 0), OnList::Highlight(0));
        assert_eq!(on_list_with(Key::ArrowDown, 4), OnList::Highlight(4));
    }

    #[test]
    fn home_and_end_go_to_the_first_and_last_enabled_options() {
        assert_eq!(on_list_with(Key::Home, 3), OnList::Highlight(0));
        assert_eq!(on_list_with(Key::PageUp, 3), OnList::Highlight(0));
        assert_eq!(on_list_with(Key::End, 1), OnList::Highlight(4));
        assert_eq!(on_list_with(Key::PageDown, 1), OnList::Highlight(4));
    }

    #[test]
    fn enter_and_space_pick_the_highlighted_option() {
        assert_eq!(on_list_with(Key::Enter, 3), OnList::Pick(3));
        assert_eq!(on_list_with(Key::Space, 3), OnList::Pick(3));
    }

    #[test]
    fn escape_closes_without_a_pick() {
        assert_eq!(on_list_with(Key::Escape, 3), OnList::Close);
    }

    #[test]
    fn tab_is_held_in_the_list() {
        assert_eq!(on_list_with(Key::Tab, 3), OnList::Hold);
    }

    #[test]
    fn a_letter_in_the_list_moves_to_the_match_and_holds_when_there_is_none() {
        assert_eq!(on_list_with(Key::Letter('x'), 0), OnList::Highlight(4));
        assert_eq!(on_list_with(Key::Letter('z'), 0), OnList::Hold);
    }
}
