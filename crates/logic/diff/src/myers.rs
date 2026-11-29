//! The Myers diff: a shortest edit script between two lists of tokens.

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Op {
    Equal,
    Delete,
    Insert,
}

/// The script that turns `old` into `new`, one token at a time.
pub(crate) fn diff_ops<'a>(old: &[&'a str], new: &[&'a str]) -> Vec<(Op, &'a str)> {
    let n = old.len();
    let m = new.len();

    if n == 0 && m == 0 {
        return Vec::new();
    }

    if n == 0 {
        return new.iter().map(|&token| (Op::Insert, token)).collect();
    }

    if m == 0 {
        return old.iter().map(|&token| (Op::Delete, token)).collect();
    }

    backtrack(old, new, &search(old, new))
}

/// The slot of diagonal `k` (`x - y`) in a round's list, whose middle slot is
/// diagonal 0.
fn slot(round: &[usize], k: isize) -> usize {
    (round.len() / 2).wrapping_add_signed(k)
}

/// Whether the path to diagonal `k` in round `d` comes down from `k + 1` (an
/// insertion) rather than right from `k - 1` (a deletion). A tie goes right.
fn comes_down(furthest: &[usize], k: isize, d: isize) -> bool {
    k == -d || (k != d && furthest[slot(furthest, k - 1)] < furthest[slot(furthest, k + 1)])
}

/// For each round `d`, the furthest `x` reached on each diagonal before it, up
/// to the round that reaches the end of both lists.
fn search(old: &[&str], new: &[&str]) -> Vec<Vec<usize>> {
    let max = (old.len() + new.len()).cast_signed();
    // One slot for each diagonal from -max to max.
    let mut furthest = vec![0usize; (-max..=max).count()];
    let mut trace: Vec<Vec<usize>> = Vec::new();

    for d in 0..=max {
        trace.push(furthest.clone());
        let mut next = furthest.clone();
        for k in (-d..=d).step_by(2) {
            let mut x = if comes_down(&furthest, k, d) {
                furthest[slot(&furthest, k + 1)]
            } else {
                furthest[slot(&furthest, k - 1)] + 1
            };
            let mut y = x.wrapping_add_signed(-k);

            // Follow diagonal (matching elements)
            while x < old.len() && y < new.len() && old[x] == new[y] {
                x += 1;
                y += 1;
            }

            next[slot(&furthest, k)] = x;

            if x >= old.len() && y >= new.len() {
                return trace;
            }
        }
        furthest = next;
    }

    trace
}

/// Walks the trace from the end of both lists back to their start.
fn backtrack<'a>(old: &[&'a str], new: &[&'a str], trace: &[Vec<usize>]) -> Vec<(Op, &'a str)> {
    let equal = |&token: &&'a str| (Op::Equal, token);
    let mut ops = Vec::new();
    let mut x = old.len();
    let mut k = x.cast_signed() - new.len().cast_signed();

    for (d, furthest) in trace.iter().enumerate().skip(1).rev() {
        let down = comes_down(furthest, k, d.cast_signed());
        let from_k = if down { k + 1 } else { k - 1 };
        let from_x = furthest[slot(furthest, from_k)];
        // One edit leads from there to this diagonal; the rest of the way to
        // `x` is equal tokens.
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

    // Round 0 has no edit: all that is left is equal.
    ops.extend(old[..x].iter().rev().map(equal));
    ops.reverse();
    ops
}
