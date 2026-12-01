//! What a key does to the tabs. Pure: the component turns a keyboard event
//! into a [`Key`], asks here and acts on the answer.

/// The keys a horizontal tablist answers. Up and Down are the page's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Key {
    ArrowLeft,
    ArrowRight,
    End,
    Home,
}

/// The tab that takes the tablist's place in the tab order: the one that has
/// focus, since an arrow the owner refused leaves focus off the selected tab; or
/// the selected one; or the first that is not disabled when the selection is
/// disabled or there is none. `None` when every tab is disabled.
pub(super) fn tab_stop(
    enabled: &[bool],
    selected: Option<usize>,
    focused: Option<usize>,
) -> Option<usize> {
    let usable = |index: &usize| enabled.get(*index).copied().unwrap_or(false);
    focused
        .filter(usable)
        .or_else(|| selected.filter(usable))
        .or_else(|| enabled.iter().position(|&on| on))
}

/// The tab a key moves to from the tab at `from`, skipping disabled ones. The
/// arrows wrap round, as Radix's do. `None` when no tab can take focus.
pub(super) fn target(key: Key, enabled: &[bool], from: usize) -> Option<usize> {
    let count = enabled.len();
    if count == 0 {
        return None;
    }
    let first_enabled_from = |start: usize, step: usize| {
        (0..count)
            .map(|offset| (start + step * offset) % count)
            .find(|&index| enabled[index])
    };
    match key {
        Key::Home => first_enabled_from(0, 1),
        Key::End => first_enabled_from(count - 1, count - 1),
        Key::ArrowRight => first_enabled_from(from + 1, 1),
        Key::ArrowLeft => first_enabled_from(from + count - 1, count - 1),
    }
}

/// The value that picking the tab at `index` selects: `None` when that tab is
/// already the selected one, or there is none at `index`.
pub(super) fn picked(values: &[String], selected: Option<usize>, index: usize) -> Option<&str> {
    if selected == Some(index) {
        return None;
    }
    values.get(index).map(String::as_str)
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [bool; 3] = [true, true, true];
    const MIDDLE_OFF: [bool; 3] = [true, false, true];

    #[test]
    fn an_arrow_goes_to_the_next_tab_and_wraps_at_the_ends() {
        assert_eq!(target(Key::ArrowRight, &ALL, 0), Some(1));
        assert_eq!(target(Key::ArrowRight, &ALL, 2), Some(0));
        assert_eq!(target(Key::ArrowLeft, &ALL, 1), Some(0));
        assert_eq!(target(Key::ArrowLeft, &ALL, 0), Some(2));
    }

    #[test]
    fn home_and_end_go_to_the_ends() {
        assert_eq!(target(Key::Home, &ALL, 2), Some(0));
        assert_eq!(target(Key::End, &ALL, 0), Some(2));
        assert_eq!(target(Key::Home, &ALL, 0), Some(0));
        assert_eq!(target(Key::End, &ALL, 2), Some(2));
    }

    #[test]
    fn disabled_tabs_are_skipped() {
        assert_eq!(target(Key::ArrowRight, &MIDDLE_OFF, 0), Some(2));
        assert_eq!(target(Key::ArrowLeft, &MIDDLE_OFF, 2), Some(0));
        assert_eq!(target(Key::Home, &[false, true, true], 2), Some(1));
        assert_eq!(target(Key::End, &[true, true, false], 0), Some(1));
    }

    #[test]
    fn a_lone_enabled_tab_is_its_own_target() {
        assert_eq!(target(Key::ArrowRight, &[false, true], 1), Some(1));
        assert_eq!(target(Key::ArrowLeft, &[false, true], 1), Some(1));
    }

    #[test]
    fn no_enabled_tab_is_no_target() {
        for key in [Key::ArrowLeft, Key::ArrowRight, Key::End, Key::Home] {
            assert_eq!(target(key, &[false, false], 0), None);
            assert_eq!(target(key, &[], 0), None);
        }
    }

    #[test]
    fn the_selected_tab_is_the_tab_stop() {
        assert_eq!(tab_stop(&ALL, Some(1), None), Some(1));
    }

    #[test]
    fn with_no_usable_selection_the_first_enabled_tab_is_the_tab_stop() {
        assert_eq!(tab_stop(&ALL, None, None), Some(0));
        assert_eq!(tab_stop(&[false, true, true], None, None), Some(1));
        assert_eq!(tab_stop(&MIDDLE_OFF, Some(1), None), Some(0));
        assert_eq!(tab_stop(&ALL, Some(7), None), Some(0));
        assert_eq!(tab_stop(&[false, false], Some(0), None), None);
    }

    #[test]
    fn a_pick_selects_another_tab_and_nothing_else() {
        let values = ["a".to_owned(), "b".to_owned()];
        assert_eq!(picked(&values, Some(0), 1), Some("b"));
        assert_eq!(picked(&values, None, 0), Some("a"));
        assert_eq!(picked(&values, Some(1), 1), None);
        assert_eq!(picked(&values, Some(0), 2), None);
    }

    #[test]
    fn the_tab_with_focus_is_the_tab_stop_even_when_another_is_selected() {
        assert_eq!(tab_stop(&ALL, Some(0), Some(2)), Some(2));
        assert_eq!(tab_stop(&MIDDLE_OFF, Some(0), Some(1)), Some(0));
    }
}
