//! Typing to find an item, as Radix's `useTypeaheadSearch` does it: letters
//! typed close together make one search, and a letter typed alone steps to the
//! next item that starts with it.

use std::time::Duration;

/// An item of a list that typing can find.
pub(in crate::primitives) trait Candidate {
    /// What the user reads, and what a search is matched against.
    fn label(&self) -> &str;

    /// A disabled item is never found.
    fn disabled(&self) -> bool {
        false
    }
}

/// How long after a letter the search is kept. Each letter starts it again.
const KEEP: Duration = Duration::from_millis(1000);

#[derive(Clone, Debug, Default)]
pub(in crate::primitives) struct Typeahead {
    search: String,
    last: Option<Duration>,
}

impl Typeahead {
    /// Whether a search is running at `now`: a space then belongs to it.
    pub(in crate::primitives) fn is_typing(&self, now: Duration) -> bool {
        !self.search.is_empty()
            && self
                .last
                .is_some_and(|last| now.saturating_sub(last) <= KEEP)
    }

    /// Adds a letter to the search, or starts a new one when the last was too
    /// long ago.
    pub(in crate::primitives) fn push(&mut self, letter: char, now: Duration) {
        if !self.is_typing(now) {
            self.search.clear();
        }
        self.search.push(letter);
        self.last = Some(now);
    }

    /// The item the search lands on, counting from `current`, among the
    /// items that are not disabled. `None` when nothing matches, or when
    /// the match is `current` itself.
    ///
    /// The same letter typed again and again is one letter, so it goes
    /// round the items that start with it. A search of one letter skips
    /// `current`; a longer one may stay on it.
    pub(in crate::primitives) fn find(
        &self,
        options: &[impl Candidate],
        current: Option<usize>,
    ) -> Option<usize> {
        let mut letters = self.search.chars();
        let first = letters.next()?;
        let repeated = self.search.chars().count() > 1 && letters.all(|letter| letter == first);
        let wanted: String = if repeated {
            first.to_string()
        } else {
            self.search.clone()
        }
        .to_ascii_lowercase();
        let enabled: Vec<usize> = (0..options.len())
            .filter(|&index| !options[index].disabled())
            .collect();
        let start = current
            .and_then(|current| enabled.iter().position(|&index| index == current))
            .unwrap_or(0);
        let skip_current = wanted.chars().count() == 1;
        let found = (0..enabled.len())
            .map(|step| enabled[(start + step) % enabled.len()])
            .filter(|&index| !(skip_current && Some(index) == current))
            .find(|&index| {
                options[index]
                    .label()
                    .to_ascii_lowercase()
                    .starts_with(&wanted)
            })?;
        (Some(found) != current).then_some(found)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const START: Duration = Duration::from_secs(10);

    struct Item {
        label: &'static str,
        disabled: bool,
    }

    impl Candidate for Item {
        fn label(&self) -> &str {
            self.label
        }

        fn disabled(&self) -> bool {
            self.disabled
        }
    }

    fn options(labels: &[&'static str]) -> Vec<Item> {
        labels
            .iter()
            .map(|&label| Item {
                label,
                disabled: false,
            })
            .collect()
    }

    fn typed(letters: &str) -> Typeahead {
        let mut typeahead = Typeahead::default();
        for letter in letters.chars() {
            typeahead.push(letter, START);
        }
        typeahead
    }

    #[test]
    fn a_letter_finds_the_first_option_that_starts_with_it() {
        let options = options(&["HTML", "JavaScript", "JSON", "URL", "XML"]);
        assert_eq!(typed("u").find(&options, Some(0)), Some(3));
        assert_eq!(
            typed("U").find(&options, Some(0)),
            Some(3),
            "case is ignored"
        );
    }

    #[test]
    fn a_letter_steps_to_the_next_option_that_starts_with_it() {
        let options = options(&["HTML", "JavaScript", "JSON", "URL"]);
        assert_eq!(typed("j").find(&options, Some(0)), Some(1));
        assert_eq!(typed("j").find(&options, Some(1)), Some(2));
        assert_eq!(
            typed("j").find(&options, Some(2)),
            Some(1),
            "and round again"
        );
    }

    #[test]
    fn a_longer_search_may_stay_where_it_is_but_reports_no_move() {
        let options = options(&["Tab", "Table", "Tablet"]);
        assert_eq!(typed("tab").find(&options, Some(0)), None);
        assert_eq!(typed("tabl").find(&options, Some(0)), Some(1));
        assert_eq!(typed("tabl").find(&options, Some(1)), None, "already there");
    }

    #[test]
    fn one_letter_typed_over_and_over_cycles() {
        let options = options(&["Apple", "Avocado", "Banana", "Apricot"]);
        assert_eq!(typed("aa").find(&options, Some(0)), Some(1));
        assert_eq!(typed("aaa").find(&options, Some(3)), Some(0));
    }

    #[test]
    fn a_letter_that_matches_nothing_finds_nothing() {
        let options = options(&["HTML", "JSON"]);
        assert_eq!(typed("z").find(&options, Some(0)), None);
    }

    #[test]
    fn a_disabled_option_is_never_found() {
        let mut options = options(&["Alpha", "Beta", "Bravo"]);
        options[1].disabled = true;
        assert_eq!(typed("b").find(&options, Some(0)), Some(2));
    }

    #[test]
    fn with_nothing_current_it_starts_at_the_first_option() {
        let options = options(&["Beta", "Bravo"]);
        assert_eq!(typed("b").find(&options, None), Some(0));
    }

    #[test]
    fn no_options_find_nothing() {
        assert_eq!(typed("b").find(&options(&[]), None), None);
    }

    #[test]
    fn letters_close_together_make_one_search() {
        let options = options(&["HTML", "JavaScript", "JSON"]);
        let mut typeahead = Typeahead::default();
        typeahead.push('j', START);
        typeahead.push('s', START + Duration::from_millis(900));
        assert_eq!(typeahead.find(&options, Some(0)), Some(2), "js is JSON");
    }

    #[test]
    fn a_letter_after_a_pause_starts_a_new_search() {
        let options = options(&["HTML", "JavaScript", "JSON"]);
        let mut typeahead = Typeahead::default();
        typeahead.push('j', START);
        typeahead.push('s', START + Duration::from_millis(1001));
        assert_eq!(
            typeahead.find(&options, Some(0)),
            None,
            "s alone matches nothing"
        );
    }

    #[test]
    fn it_is_typing_only_while_the_last_letter_is_fresh() {
        let mut typeahead = Typeahead::default();
        assert!(!typeahead.is_typing(START));
        typeahead.push('j', START);
        assert!(typeahead.is_typing(START + Duration::from_millis(1000)));
        assert!(!typeahead.is_typing(START + Duration::from_millis(1001)));
    }
}
