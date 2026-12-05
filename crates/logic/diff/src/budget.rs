//! How much work a diff may do (ADR-0033's rule for a built-in that takes
//! untrusted text: a bound, and not a wait).

/// One diagonal of the search, or one comparison of two tokens, costs a unit
/// (a comparison of long tokens a few more). The units of a search also bound
/// the memory it keeps, since each diagonal of each round is a word of it:
/// 8 million units is at most 8 million words, 32 MiB on wasm32, and a search
/// of `D` edits needs about `D² / 2` of them, so `D` up to about 4,000 is
/// found exactly.
const UNITS: usize = 8_000_000;

/// The work a diff has left.
pub(crate) struct Budget {
    left: usize,
}

impl Budget {
    pub(crate) fn new() -> Self {
        Self::of(UNITS)
    }

    pub(crate) fn of(units: usize) -> Self {
        Self { left: units }
    }

    /// Takes `cost` units, or says there are not that many and leaves none:
    /// whatever asks next is told so too.
    pub(crate) fn spend(&mut self, cost: usize) -> Option<()> {
        let Some(left) = self.left.checked_sub(cost) else {
            self.left = 0;
            return None;
        };
        self.left = left;
        Some(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn units_are_spent_until_there_are_none() {
        let mut budget = Budget::of(3);
        assert_eq!(budget.spend(2), Some(()));
        assert_eq!(budget.spend(1), Some(()));
        assert_eq!(budget.spend(1), None);
    }

    #[test]
    fn a_cost_that_does_not_fit_leaves_nothing_for_the_next() {
        let mut budget = Budget::of(3);
        assert_eq!(budget.spend(4), None);
        assert_eq!(budget.spend(1), None);
    }

    #[test]
    fn the_whole_budget_can_be_spent_at_once() {
        assert_eq!(Budget::of(3).spend(3), Some(()));
        assert_eq!(Budget::of(0).spend(1), None);
    }

    #[test]
    fn a_new_budget_is_eight_million_units() {
        assert_eq!(Budget::new().spend(8_000_000), Some(()));
        assert_eq!(Budget::new().spend(8_000_001), None);
    }
}
