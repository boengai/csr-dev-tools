//! The search against the one it replaced, which kept the whole table of
//! every round, and what it does when its budget runs out.

use super::*;

/// The search as it was before the budget: a table of every diagonal for every
/// round, `O(D·(N+M))`. It is the reference the compact one is held to.
mod reference {
    use super::Op;

    fn slot(round: &[usize], k: isize) -> usize {
        (round.len() / 2).wrapping_add_signed(k)
    }

    fn comes_down(furthest: &[usize], k: isize, d: isize) -> bool {
        k == -d || (k != d && furthest[slot(furthest, k - 1)] < furthest[slot(furthest, k + 1)])
    }

    pub(super) fn diff<'a>(old: &[&'a str], new: &[&'a str]) -> Vec<(Op, &'a str)> {
        let (n, m) = (old.len(), new.len());
        let max = (n + m).cast_signed();
        let mut furthest = vec![0usize; (-max..=max).count()];
        let mut trace: Vec<Vec<usize>> = Vec::new();
        'rounds: for d in 0..=max {
            trace.push(furthest.clone());
            let mut next = furthest.clone();
            for k in (-d..=d).step_by(2) {
                let mut x = if comes_down(&furthest, k, d) {
                    furthest[slot(&furthest, k + 1)]
                } else {
                    furthest[slot(&furthest, k - 1)] + 1
                };
                let mut y = x.wrapping_add_signed(-k);
                while x < n && y < m && old[x] == new[y] {
                    x += 1;
                    y += 1;
                }
                next[slot(&furthest, k)] = x;
                if x >= n && y >= m {
                    break 'rounds;
                }
            }
            furthest = next;
        }
        let equal = |&token: &&'a str| (Op::Equal, token);
        let mut ops = Vec::new();
        let mut x = n;
        let mut k = n.cast_signed() - m.cast_signed();
        for (d, furthest) in trace.iter().enumerate().skip(1).rev() {
            let down = comes_down(furthest, k, d.cast_signed());
            let from_k = if down { k + 1 } else { k - 1 };
            let from_x = furthest[slot(furthest, from_k)];
            let after_edit = if down { from_x } else { from_x + 1 };
            ops.extend(old[after_edit..x].iter().rev().map(equal));
            ops.push(if down {
                (Op::Insert, new[from_x.wrapping_add_signed(-from_k)])
            } else {
                (Op::Delete, old[from_x])
            });
            x = from_x;
            k = from_k;
        }
        ops.extend(old[..x].iter().rev().map(equal));
        ops.reverse();
        ops
    }
}

const ALPHABET: [&str; 3] = ["a", "b", "c"];

/// Every list of up to `longest` tokens over the alphabet.
fn lists(longest: usize) -> Vec<Vec<&'static str>> {
    let mut all = vec![Vec::new()];
    let mut last = all.clone();
    for _ in 0..longest {
        last = last
            .iter()
            .flat_map(|list| ALPHABET.map(|token| [&list[..], &[token]].concat()))
            .collect();
        all.extend(last.clone());
    }
    all
}

fn script<'a>(old: &[&'a str], new: &[&'a str], units: usize) -> Script<'a> {
    diff_ops(old, new, &mut Budget::of(units))
}

/// The same script, token for token and tie for tie, for every pair of up to
/// five tokens: the budget's table is only a smaller copy of the old one.
#[test]
fn the_compact_search_finds_the_script_the_full_table_found() {
    let all = lists(5);
    for old in &all {
        for new in &all {
            if old.is_empty() || new.is_empty() {
                continue;
            }
            let found = script(old, new, usize::MAX);
            assert!(found.minimal, "{old:?} {new:?}");
            assert_eq!(found.ops, reference::diff(old, new), "{old:?} {new:?}");
        }
    }
}

/// The same on longer lists, from a generator with few distinct tokens so that
/// there are ties to break.
#[test]
fn the_same_script_on_longer_lists() {
    let mut seed = 12_345_u64;
    let mut next = move |bound: u64| {
        seed = seed
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (seed >> 33) % bound
    };
    for _ in 0..400 {
        let (n, m) = (next(30) + 1, next(30) + 1);
        let old: Vec<&str> = (0..n)
            .map(|_| ALPHABET[usize::try_from(next(3)).unwrap()])
            .collect();
        let new: Vec<&str> = (0..m)
            .map(|_| ALPHABET[usize::try_from(next(3)).unwrap()])
            .collect();
        assert_eq!(
            script(&old, &new, usize::MAX).ops,
            reference::diff(&old, &new),
            "{old:?} {new:?}"
        );
    }
}

/// A script turns `old` into `new`: what is not inserted is `old`, what is not
/// deleted is `new`.
fn rebuilds(ops: &[(Op, &str)], old: &[&str], new: &[&str]) -> bool {
    let kept = |gone: Op| -> Vec<&str> {
        ops.iter()
            .filter(|(op, _)| *op != gone)
            .map(|&(_, token)| token)
            .collect()
    };
    kept(Op::Insert) == old && kept(Op::Delete) == new
}

#[test]
fn a_search_that_fits_is_minimal() {
    // `a` against `b`: the rounds take 2, 2 and 2 units, and 6 is what they cost.
    assert!(script(&["a"], &["b"], 6).minimal);
    assert!(!script(&["a"], &["b"], 5).minimal);
}

#[test]
fn the_comparisons_of_the_snake_are_what_the_budget_pays_for() {
    // The same lists, longer tokens: each comparison of two of one length is
    // one unit and one more for every 32 bytes: the same search costs 8, not 6.
    let (a, b) = ("a".repeat(64), "b".repeat(64));
    let (old, new) = ([a.as_str()], [b.as_str()]);
    assert!(script(&old, &new, 8).minimal);
    assert!(!script(&old, &new, 7).minimal);
    assert_eq!(compare_cost(&a, &b), 3);
    assert_eq!(compare_cost(&a, "b"), 1);
    assert_eq!(compare_cost("a", "b"), 1);
    assert_eq!(compare_cost("", ""), 1);
}

#[test]
fn a_search_that_does_not_fit_is_the_coarse_script() {
    let old = ["h", "a", "b", "c", "t"];
    let new = ["h", "x", "y", "t"];
    let found = script(&old, &new, 3);
    assert!(!found.minimal);
    assert_eq!(
        found.ops,
        [
            (Op::Equal, "h"),
            (Op::Delete, "a"),
            (Op::Delete, "b"),
            (Op::Delete, "c"),
            (Op::Insert, "x"),
            (Op::Insert, "y"),
            (Op::Equal, "t"),
        ]
    );
    assert!(rebuilds(&found.ops, &old, &new));
}

#[test]
fn the_coarse_script_is_minimal_when_a_middle_is_empty() {
    // Out of budget, but all that differs is `c` at the end.
    let found = script(&["a", "b"], &["a", "b", "c"], 1);
    assert!(found.minimal);
    assert_eq!(
        found.ops,
        [(Op::Equal, "a"), (Op::Equal, "b"), (Op::Insert, "c")]
    );
    let found = script(&["a", "b", "c"], &["a", "b"], 1);
    assert!(found.minimal);
    assert_eq!(found.ops.last(), Some(&(Op::Delete, "c")));
}

#[test]
fn the_head_and_the_tail_never_overlap() {
    // `a a` against `a`: the head takes the one `a`, and the tail has none.
    let found = script(&["a", "a"], &["a"], 1);
    assert_eq!(found.ops, [(Op::Equal, "a"), (Op::Delete, "a")]);
    let found = script(&["a"], &["a", "a"], 1);
    assert_eq!(found.ops, [(Op::Equal, "a"), (Op::Insert, "a")]);
}

/// Whatever the budget, the script turns `old` into `new`.
#[test]
fn every_script_rebuilds_both_lists_whatever_the_budget() {
    let all = lists(4);
    for old in &all {
        for new in &all {
            for units in [0, 1, 3, 10, usize::MAX] {
                let found = script(old, new, units);
                assert!(rebuilds(&found.ops, old, new), "{old:?} {new:?} {units}");
            }
        }
    }
}

#[test]
fn nothing_to_compare_is_not_a_search() {
    let found = script(&[], &[], 0);
    assert!(found.ops.is_empty() && found.minimal);
    let found = script(&[], &["a", "b"], 0);
    assert_eq!(found.ops, [(Op::Insert, "a"), (Op::Insert, "b")]);
    assert!(found.minimal);
    let found = script(&["a"], &[], 0);
    assert_eq!(found.ops, [(Op::Delete, "a")]);
    assert!(found.minimal);
}

/// An empty side is answered with no search, so it costs none of the budget:
/// a text diffed against nothing is the same cheap answer whatever its size.
#[test]
fn an_empty_side_costs_no_budget() {
    let mut budget = Budget::of(5);
    diff_ops(&[], &["a", "b"], &mut budget);
    diff_ops(&["a"], &[], &mut budget);
    diff_ops(&[], &[], &mut budget);
    assert_eq!(budget.spend(5), Some(()));
}
