//! The Myers diff: a shortest edit script between two lists of tokens, found
//! within a work budget.

use crate::budget::Budget;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Op {
    Equal,
    Delete,
    Insert,
}

/// The tokens turned into one list of edits: what was found, and whether it is
/// the shortest there is.
pub(crate) struct Script<'a> {
    pub(crate) ops: Vec<(Op, &'a str)>,
    /// `false` when the budget ran out, and the script is the coarse one.
    pub(crate) minimal: bool,
}

/// The script that turns `old` into `new`, one token at a time. Past `budget`
/// it is the coarse one ([`coarse`]) and not the shortest.
pub(crate) fn diff_ops<'a>(old: &[&'a str], new: &[&'a str], budget: &mut Budget) -> Script<'a> {
    if old.is_empty() || new.is_empty() {
        return coarse(old, new);
    }
    match search(old, new, budget) {
        Some((trace, end)) => Script {
            ops: backtrack(old, new, &trace, end),
            minimal: true,
        },
        None => coarse(old, new),
    }
}

/// Whether two tokens are the same, and what telling cost: a unit, and one
/// more for each 32 bytes the two share from their start, since `==` reads on
/// while they agree. Tokens of another length are told apart at once, and two
/// that differ at their start cost no more than that unit. The bytes are read
/// once, and only as far as they agree.
fn same(a: &str, b: &str, budget: &mut Budget) -> Option<bool> {
    if a.len() != b.len() {
        budget.spend(1)?;
        return Some(false);
    }
    let ((chunks, rest), (other_chunks, other_rest)) = (
        a.as_bytes().as_chunks::<32>(),
        b.as_bytes().as_chunks::<32>(),
    );
    let agreed = chunks
        .iter()
        .zip(other_chunks)
        .take_while(|(x, y)| x == y)
        .count();
    budget.spend(1 + agreed)?;
    Some(agreed == chunks.len() && rest == other_rest)
}

/// The furthest `x` reached on each diagonal of one round: the diagonals `-d`
/// to `d`, two apart, so the diagonal at place `i` is `k = 2i - d`. A table of
/// every diagonal for every round is `O(D·(N+M))`; this is `O(D²)`, and the
/// budget holds `D²` to a size.
type Round = Vec<usize>;

/// Whether the path to the diagonal at place `i` in round `d` comes down from
/// the diagonal above it (an insertion) rather than right from the one below
/// (a deletion). A tie goes right. `before` is the round before `d`: its place
/// `i` is the diagonal above, and its place `i - 1` the one below.
fn comes_down(before: &Round, i: usize, d: usize) -> bool {
    i == 0 || (i != d && before[i - 1] < before[i])
}

/// For each round `d`, the furthest `x` reached on each diagonal before it, up
/// to the round that reaches the end of both lists. `None` once the work of
/// the rounds has used the budget up. With the trace, the place of the diagonal
/// the last round ended on.
fn search(old: &[&str], new: &[&str], budget: &mut Budget) -> Option<(Vec<Round>, usize)> {
    let max = old.len() + new.len();
    let mut trace: Vec<Round> = Vec::new();
    let mut before: Round = Vec::new();

    for d in 0..=max {
        let mut round: Round = Vec::with_capacity(d + 1);
        for i in 0..=d {
            let mut x = if d == 0 {
                0
            } else if comes_down(&before, i, d) {
                before[i]
            } else {
                before[i - 1] + 1
            };
            // On diagonal `2i - d`, `y = x - k`.
            let mut y = x + d - 2 * i;
            budget.spend(1)?;

            // Follow diagonal (matching elements)
            while x < old.len() && y < new.len() && same(old[x], new[y], budget)? {
                x += 1;
                y += 1;
            }

            round.push(x);

            if x >= old.len() && y >= new.len() {
                trace.push(before);
                return Some((trace, i));
            }
        }
        trace.push(before);
        before = round;
    }

    None
}

/// Walks the trace from the end of both lists back to their start.
fn backtrack<'a>(
    old: &[&'a str],
    new: &[&'a str],
    trace: &[Round],
    end: usize,
) -> Vec<(Op, &'a str)> {
    let equal = |&token: &&'a str| (Op::Equal, token);
    let mut ops = Vec::new();
    let mut x = old.len();
    let mut i = end;

    for (d, before) in trace.iter().enumerate().skip(1).rev() {
        let down = comes_down(before, i, d);
        // The place the path came from, in `before`.
        let from = if down { i } else { i - 1 };
        let from_x = before[from];
        // One edit leads from there to this diagonal; the rest of the way to
        // `x` is equal tokens.
        let after_edit = if down { from_x } else { from_x + 1 };
        ops.extend(old[after_edit..x].iter().rev().map(equal));
        ops.push(if down {
            // `y = x - k` on the diagonal `2·from - (d - 1)`.
            (Op::Insert, new[from_x + d - 1 - 2 * from])
        } else {
            (Op::Delete, old[from_x])
        });
        x = from_x;
        i = from;
    }

    // Round 0 has no edit: all that is left is equal.
    ops.extend(old[..x].iter().rev().map(equal));
    ops.reverse();
    ops
}

/// The script that needs no search: the tokens `old` and `new` start with and
/// end with in common stay, and what lies between them is removed, then added.
/// It turns `old` into `new`, and is the shortest only when one of the two
/// middles is empty, which is also all it claims.
fn coarse<'a>(old: &[&'a str], new: &[&'a str]) -> Script<'a> {
    let head = old.iter().zip(new).take_while(|(a, b)| a == b).count();
    let tail = old[head..]
        .iter()
        .rev()
        .zip(new[head..].iter().rev())
        .take_while(|(a, b)| a == b)
        .count();
    let equal = |&token: &&'a str| (Op::Equal, token);
    let removed = &old[head..old.len() - tail];
    let added = &new[head..new.len() - tail];
    let mut ops: Vec<(Op, &'a str)> = old[..head].iter().map(equal).collect();
    ops.extend(removed.iter().map(|&token| (Op::Delete, token)));
    ops.extend(added.iter().map(|&token| (Op::Insert, token)));
    ops.extend(old[old.len() - tail..].iter().map(equal));
    Script {
        ops,
        minimal: removed.is_empty() || added.is_empty(),
    }
}

#[cfg(test)]
mod tests;
