//! Which elements of a root Tab reaches, in what order, and what one
//! press of Tab in it must do. No browser types, so it is tested natively;
//! `tab_wrap` reads the facts from the page.

use std::collections::{HashMap, HashSet};

/// An element of the root that could be a Tab stop, as the page has it.
#[derive(Clone, Copy, Debug)]
pub(super) struct Candidate {
    /// The `tabIndex` property.
    pub(super) tab_index: i32,
    pub(super) has_tabindex_attribute: bool,
    /// An editing host, or an audio or video player with controls: Tab
    /// reaches it with no `tabindex`, though `tabIndex` may read -1.
    pub(super) tabbable_by_default: bool,
    pub(super) state: State,
    /// Set for a radio button that has a name.
    pub(super) radio: Option<Radio>,
}

/// What bars an element from Tab whatever its `tabindex`.
#[derive(Clone, Copy, Debug)]
pub(super) struct State {
    /// Rendered, and not made invisible.
    pub(super) shown: bool,
    pub(super) disabled: bool,
    /// Inside an inert subtree of the root, by the `inert` attribute or by
    /// CSS `interactivity`.
    pub(super) inert: bool,
}

/// Whether CSS `interactivity` bars an element, from the computed value on it
/// and on each element above it up to the root. One `inert` among them is
/// enough: Chromium keeps focus out of that whole subtree, even from an
/// element in it that computes `auto` again. A browser without the property
/// reads it as empty.
pub(super) fn is_css_inert(from_element_to_root: impl IntoIterator<Item = String>) -> bool {
    from_element_to_root
        .into_iter()
        .any(|value| value == "inert")
}

/// A radio button's place in its group.
#[derive(Clone, Copy, Debug)]
pub(super) struct Radio {
    /// The same number for the radios that share a name and a form.
    pub(super) group: usize,
    pub(super) checked: bool,
}

impl Candidate {
    fn is_stop(self) -> bool {
        let by_default = self.tabbable_by_default && !self.has_tabindex_attribute;
        let State {
            shown,
            disabled,
            inert,
        } = self.state;
        shown && !disabled && !inert && (self.tab_index >= 0 || by_default)
    }
}

/// Where focus is when Tab is pressed.
#[derive(Clone, Copy, Debug)]
pub(super) enum Focus {
    /// On the root itself.
    Container,
    /// On this candidate.
    On(usize),
    /// On an element of the root that is no candidate, such as a
    /// scroll area. `before` candidates precede it in the document.
    Between { before: usize },
}

/// What the press must do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Press {
    /// Left to the browser, which keeps focus in the root.
    Browser,
    /// Prevented: there is nowhere in the root to go.
    Block,
    /// Prevented, and this candidate is focused.
    Wrap(usize),
    /// Prevented, and this candidate is focused, with no wrap: it is next,
    /// but the browser might pass over it and leave the root.
    Step(usize),
}

/// For each radio group that has one, the member that is its only stop for
/// this press: the one with focus, since Tab leaves the group from there, or
/// else the checked one. In a group with neither, every member is a stop: the
/// browser's Tab can reach any of them. Found in one pass, so a large group
/// costs no more than its size.
fn only_stops(candidates: &[Candidate], focus: Focus) -> HashMap<usize, usize> {
    let mut only = HashMap::new();
    for (index, member) in candidates.iter().enumerate() {
        let Some(radio) = member.radio.filter(|_| member.is_stop()) else {
            continue;
        };
        if matches!(focus, Focus::On(on) if on == index) {
            only.insert(radio.group, index);
        } else if radio.checked {
            only.entry(radio.group).or_insert(index);
        }
    }
    only
}

/// The stops, as indices into the candidates, in the order Tab visits them.
fn tab_order(candidates: &[Candidate], focus: Focus) -> Vec<usize> {
    let only = only_stops(candidates, focus);
    let mut stops: Vec<usize> = (0..candidates.len())
        .filter(|&index| candidates[index].is_stop())
        .filter(|&index| {
            candidates[index]
                .radio
                .and_then(|radio| only.get(&radio.group))
                .is_none_or(|&stop| stop == index)
        })
        .collect();
    // A positive `tabindex` goes first, lowest first; the sort is stable, so
    // equal ones, and then all the rest, stay in document order.
    stops.sort_by_key(|&index| match candidates[index].tab_index {
        positive @ 1.. => (false, positive),
        _ => (true, 0),
    });
    stops
}

/// A press is wrapped when no stop lies beyond focus the way it is going,
/// and not only when focus is on the first or last stop: focus can rest on
/// an element that is no stop, past the last one, and Tab must not leave
/// from there either.
///
/// A stop beyond focus does not always keep the browser in the root.
/// Chromium remembers the radio that last had focus in a group with nothing
/// checked, and passes over the others. When all that lies beyond is radios
/// of groups that also lie behind focus, the browser might pass over all of
/// it, so the next one is focused here.
pub(super) fn tab_press(candidates: &[Candidate], focus: Focus, backwards: bool) -> Press {
    let stops = tab_order(candidates, focus);
    let (Some(&first), Some(&last)) = (stops.first(), stops.last()) else {
        return Press::Block;
    };
    // The stops on each side of focus, each side in Tab order. When focus is
    // on no stop, candidates before it precede it in the document.
    let by_position =
        |at: usize| -> (Vec<usize>, Vec<usize>) { stops.iter().partition(|&&stop| stop < at) };
    let (earlier, later) = match focus {
        Focus::Container if backwards => return Press::Wrap(last),
        Focus::Container => return Press::Browser,
        Focus::On(on) => match stops.iter().position(|&stop| stop == on) {
            Some(place) => (stops[..place].to_vec(), stops[place + 1..].to_vec()),
            None => by_position(on),
        },
        Focus::Between { before } => by_position(before),
    };
    let (beyond, behind, next, other_end) = if backwards {
        let next = earlier.last().copied();
        (earlier, later, next, last)
    } else {
        let next = later.first().copied();
        (later, earlier, next, first)
    };
    let Some(next) = next else {
        return Press::Wrap(other_end);
    };
    let group_of = |&stop: &usize| candidates[stop].radio.map(|radio| radio.group);
    // Only a group with nothing checked and no focus has more than one stop,
    // so only such a group can be on both sides.
    let groups_behind: HashSet<usize> = behind.iter().filter_map(group_of).collect();
    let may_be_passed_over =
        |stop: &usize| group_of(stop).is_some_and(|group| groups_behind.contains(&group));
    if beyond.iter().all(may_be_passed_over) {
        Press::Step(next)
    } else {
        Press::Browser
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A shown, enabled button or field.
    fn stop() -> Candidate {
        Candidate {
            tab_index: 0,
            has_tabindex_attribute: false,
            tabbable_by_default: false,
            state: State {
                shown: true,
                disabled: false,
                inert: false,
            },
            radio: None,
        }
    }

    fn radio(group: usize, checked: bool) -> Candidate {
        Candidate {
            radio: Some(Radio { group, checked }),
            ..stop()
        }
    }

    /// A candidate that Tab must pass over: with one at each end, the
    /// stop between them is both the first and the last.
    fn assert_passed_over(candidate: Candidate) {
        let around = [candidate, stop(), candidate];
        assert_eq!(
            tab_press(&around, Focus::On(1), FORWARDS),
            Press::Wrap(1),
            "{candidate:?}"
        );
        assert_eq!(
            tab_press(&around, Focus::Container, BACKWARDS),
            Press::Wrap(1),
            "{candidate:?}"
        );
    }

    fn in_state(state: State) -> Candidate {
        Candidate { state, ..stop() }
    }

    #[test]
    fn an_element_that_is_not_shown_is_not_a_stop() {
        assert_passed_over(in_state(State {
            shown: false,
            ..stop().state
        }));
    }

    #[test]
    fn a_disabled_element_is_not_a_stop() {
        assert_passed_over(in_state(State {
            disabled: true,
            ..stop().state
        }));
    }

    #[test]
    fn an_inert_element_is_not_a_stop() {
        assert_passed_over(in_state(State {
            inert: true,
            ..stop().state
        }));
    }

    fn values(from_element_to_root: &[&str]) -> impl Iterator<Item = String> {
        from_element_to_root.iter().map(|&value| value.to_owned())
    }

    #[test]
    fn css_interactivity_inert_on_the_element_bars_it() {
        assert!(is_css_inert(values(&["inert", "auto"])));
    }

    #[test]
    fn an_inert_wrapper_bars_an_element_that_computes_auto_again() {
        // As measured in Chromium 156, where such an element refuses focus.
        assert!(is_css_inert(values(&["auto", "inert", "auto"])));
    }

    #[test]
    fn nothing_is_css_inert_without_the_value_inert() {
        assert!(!is_css_inert(values(&["auto", "auto"])));
        // A browser without `interactivity`.
        assert!(!is_css_inert(values(&["", ""])));
        assert!(!is_css_inert(values(&[])));
    }

    #[test]
    fn a_negative_tab_index_is_not_a_stop() {
        assert_passed_over(Candidate {
            tab_index: -1,
            ..stop()
        });
        assert_passed_over(Candidate {
            tab_index: -1,
            has_tabindex_attribute: true,
            tabbable_by_default: true,
            ..stop()
        });
    }

    #[test]
    fn an_editor_or_media_player_that_reads_minus_one_is_still_a_stop() {
        let editor = Candidate {
            tab_index: -1,
            tabbable_by_default: true,
            ..stop()
        };
        assert_eq!(
            tab_press(&[stop(), editor], Focus::On(1), FORWARDS),
            Press::Wrap(0)
        );
        assert_eq!(
            tab_press(&[stop(), editor], Focus::On(0), FORWARDS),
            Press::Browser
        );
    }

    const FORWARDS: bool = false;
    const BACKWARDS: bool = true;

    #[test]
    fn tab_wraps_only_off_the_last_stop() {
        let three = [stop(), stop(), stop()];
        assert_eq!(tab_press(&three, Focus::On(2), FORWARDS), Press::Wrap(0));
        assert_eq!(tab_press(&three, Focus::On(1), FORWARDS), Press::Browser);
        assert_eq!(tab_press(&three, Focus::On(0), FORWARDS), Press::Browser);
    }

    #[test]
    fn shift_tab_wraps_off_the_first_stop_and_off_the_container() {
        let three = [stop(), stop(), stop()];
        assert_eq!(tab_press(&three, Focus::On(0), BACKWARDS), Press::Wrap(2));
        assert_eq!(
            tab_press(&three, Focus::Container, BACKWARDS),
            Press::Wrap(2)
        );
        assert_eq!(tab_press(&three, Focus::On(2), BACKWARDS), Press::Browser);
        assert_eq!(
            tab_press(&three, Focus::Container, FORWARDS),
            Press::Browser
        );
    }

    #[test]
    fn with_no_stop_tab_is_blocked() {
        for backwards in [FORWARDS, BACKWARDS] {
            assert_eq!(tab_press(&[], Focus::Container, backwards), Press::Block);
        }
    }

    #[test]
    fn positive_tab_indexes_come_first_lowest_first_then_the_rest_in_document_order() {
        let at = |tab_index| Candidate {
            tab_index,
            ..stop()
        };
        // Tab visits 3 (tabindex 1), 1 (tabindex 5), 0, 2.
        let mixed = [at(0), at(5), at(0), at(1)];
        assert_eq!(tab_press(&mixed, Focus::On(2), FORWARDS), Press::Wrap(3));
        assert_eq!(tab_press(&mixed, Focus::On(3), BACKWARDS), Press::Wrap(2));
        assert_eq!(tab_press(&mixed, Focus::On(3), FORWARDS), Press::Browser);
        assert_eq!(tab_press(&mixed, Focus::On(1), FORWARDS), Press::Browser);
    }

    #[test]
    fn focus_on_something_tab_passes_over_wraps_when_no_stop_lies_beyond_it() {
        // A `tabindex="-1"` element that was clicked, between two stops and at each end.
        let passed_over = Candidate {
            tab_index: -1,
            has_tabindex_attribute: true,
            ..stop()
        };
        let around = [passed_over, stop(), passed_over, stop(), passed_over];
        assert_eq!(tab_press(&around, Focus::On(4), FORWARDS), Press::Wrap(1));
        assert_eq!(tab_press(&around, Focus::On(0), BACKWARDS), Press::Wrap(3));
        assert_eq!(tab_press(&around, Focus::On(0), FORWARDS), Press::Browser);
        assert_eq!(tab_press(&around, Focus::On(4), BACKWARDS), Press::Browser);
        for backwards in [FORWARDS, BACKWARDS] {
            assert_eq!(tab_press(&around, Focus::On(2), backwards), Press::Browser);
        }
    }

    #[test]
    fn so_does_focus_on_something_that_is_no_candidate() {
        // A scroller, say: `before` candidates precede it in the document.
        let two = [stop(), stop()];
        assert_eq!(
            tab_press(&two, Focus::Between { before: 2 }, FORWARDS),
            Press::Wrap(0)
        );
        assert_eq!(
            tab_press(&two, Focus::Between { before: 0 }, BACKWARDS),
            Press::Wrap(1)
        );
        assert_eq!(
            tab_press(&two, Focus::Between { before: 1 }, FORWARDS),
            Press::Browser
        );
        assert_eq!(
            tab_press(&two, Focus::Between { before: 1 }, BACKWARDS),
            Press::Browser
        );
        assert_eq!(
            tab_press(&two, Focus::Between { before: 0 }, FORWARDS),
            Press::Browser
        );
        assert_eq!(
            tab_press(&two, Focus::Between { before: 2 }, BACKWARDS),
            Press::Browser
        );
    }

    #[test]
    fn a_radio_group_with_nothing_checked_is_entered_at_its_near_end() {
        let ends_in_a_group = [stop(), radio(0, false), radio(0, false)];
        assert_eq!(
            tab_press(&ends_in_a_group, Focus::On(0), FORWARDS),
            Press::Browser
        );
        assert_eq!(
            tab_press(&ends_in_a_group, Focus::On(0), BACKWARDS),
            Press::Wrap(2)
        );
        assert_eq!(
            tab_press(&ends_in_a_group, Focus::Container, BACKWARDS),
            Press::Wrap(2)
        );

        let starts_with_a_group = [radio(0, false), radio(0, false), stop()];
        assert_eq!(
            tab_press(&starts_with_a_group, Focus::On(2), FORWARDS),
            Press::Wrap(0)
        );
    }

    #[test]
    fn shift_tab_from_between_two_unchecked_radios_goes_to_the_earlier_one() {
        let split = [radio(0, false), stop(), radio(0, false)];
        assert_eq!(tab_press(&split, Focus::On(1), BACKWARDS), Press::Step(0));
    }

    #[test]
    fn tab_from_between_two_unchecked_radios_goes_to_the_later_one() {
        let split = [radio(0, false), stop(), radio(0, false)];
        assert_eq!(tab_press(&split, Focus::On(1), FORWARDS), Press::Step(2));
    }

    #[test]
    fn a_split_radio_group_is_left_to_the_browser_when_another_stop_lies_beyond() {
        let then_a_button = [radio(0, false), stop(), radio(0, false), stop()];
        assert_eq!(
            tab_press(&then_a_button, Focus::On(1), FORWARDS),
            Press::Browser
        );
        let after_a_button = [stop(), radio(0, false), stop(), radio(0, false)];
        assert_eq!(
            tab_press(&after_a_button, Focus::On(2), BACKWARDS),
            Press::Browser
        );
    }

    #[test]
    fn from_no_stop_between_two_unchecked_radios_the_next_one_is_focused() {
        let split = [radio(0, false), radio(0, false)];
        let between = Focus::Between { before: 1 };
        assert_eq!(tab_press(&split, between, FORWARDS), Press::Step(1));
        assert_eq!(tab_press(&split, between, BACKWARDS), Press::Step(0));
    }

    #[test]
    fn the_radio_with_focus_stands_for_its_group_before_the_checked_one() {
        // Either side of the checked radio: from the one with focus, Tab
        // leaves the group.
        let focus_first = [radio(0, false), radio(0, true)];
        assert_eq!(
            tab_press(&focus_first, Focus::On(0), FORWARDS),
            Press::Wrap(0)
        );
        let focus_last = [radio(0, true), radio(0, false)];
        assert_eq!(
            tab_press(&focus_last, Focus::On(1), BACKWARDS),
            Press::Wrap(1)
        );
    }

    #[test]
    fn tab_leaves_a_radio_group_from_whichever_member_has_focus() {
        for checked in [false, true] {
            let ends_in_a_group = [stop(), radio(0, checked), radio(0, false)];
            for member in [1, 2] {
                assert_eq!(
                    tab_press(&ends_in_a_group, Focus::On(member), FORWARDS),
                    Press::Wrap(0)
                );
                assert_eq!(
                    tab_press(&ends_in_a_group, Focus::On(member), BACKWARDS),
                    Press::Browser
                );
            }
        }
    }

    #[test]
    fn only_the_checked_radio_of_a_group_is_a_stop() {
        let around = [radio(0, false), radio(0, true), radio(0, false)];
        for backwards in [FORWARDS, BACKWARDS] {
            assert_eq!(
                tab_press(&around, Focus::Container, BACKWARDS),
                Press::Wrap(1)
            );
            assert_eq!(tab_press(&around, Focus::On(1), backwards), Press::Wrap(1));
        }
    }

    #[test]
    fn each_radio_group_is_a_stop_of_its_own_and_a_barred_radio_does_not_count() {
        let two_groups = [radio(0, true), radio(1, false), radio(1, false)];
        assert_eq!(
            tab_press(&two_groups, Focus::On(0), FORWARDS),
            Press::Browser
        );
        assert_eq!(
            tab_press(&two_groups, Focus::Container, BACKWARDS),
            Press::Wrap(2)
        );

        let checked_but_disabled = Candidate {
            state: State {
                disabled: true,
                ..stop().state
            },
            ..radio(0, true)
        };
        let rest = [checked_but_disabled, radio(0, false), radio(0, false)];
        assert_eq!(
            tab_press(&rest, Focus::Container, BACKWARDS),
            Press::Wrap(2)
        );
    }
}
