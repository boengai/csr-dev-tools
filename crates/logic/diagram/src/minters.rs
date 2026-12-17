//! The ids a diagram's tables, columns and relations are given
//! (`src/diagram/id-minters.ts`). They are passed in, so that a test gets
//! the same ones each time (ADR-0015).

/// Where new ids come from.
pub trait IdMinters {
    fn table(&mut self) -> String;
    fn column(&mut self) -> String;
    fn relation(&mut self) -> String;
}

/// `t_1`, `t_2`, ..., each kind counting on its own: the ids of a test.
#[derive(Clone, Debug, Default)]
pub struct SequentialMinters {
    tables: u32,
    columns: u32,
    relations: u32,
}

fn next(counter: &mut u32, prefix: &str) -> String {
    *counter += 1;
    format!("{prefix}_{counter}")
}

impl IdMinters for SequentialMinters {
    fn table(&mut self) -> String {
        next(&mut self.tables, "t")
    }
    fn column(&mut self) -> String {
        next(&mut self.columns, "c")
    }
    fn relation(&mut self) -> String {
        next(&mut self.relations, "r")
    }
}

/// `t_<time>_<n>`, `c_<time>_<n>`, `r_<time>_<n>`, the time in milliseconds
/// and `n` counting from 1 per kind, both in base 36. The time is read from the
/// caller on each id, since this crate has no clock.
pub struct TimestampMinters<N: FnMut() -> u64> {
    now: N,
    tables: u32,
    columns: u32,
    relations: u32,
}

impl<N: FnMut() -> u64> TimestampMinters<N> {
    /// `now` is the time in milliseconds, as `Date.now()` gives it.
    pub const fn new(now: N) -> Self {
        Self {
            now,
            tables: 0,
            columns: 0,
            relations: 0,
        }
    }

    fn mint(now: u64, counter: &mut u32, prefix: &str) -> String {
        *counter += 1;
        format!("{prefix}_{}_{}", base36(now), base36(u64::from(*counter)))
    }
}

impl<N: FnMut() -> u64> IdMinters for TimestampMinters<N> {
    fn table(&mut self) -> String {
        let now = (self.now)();
        Self::mint(now, &mut self.tables, "t")
    }
    fn column(&mut self) -> String {
        let now = (self.now)();
        Self::mint(now, &mut self.columns, "c")
    }
    fn relation(&mut self) -> String {
        let now = (self.now)();
        Self::mint(now, &mut self.relations, "r")
    }
}

/// `Number#toString(36)` of a whole number.
pub fn base36(mut value: u64) -> String {
    const DIGITS: &[u8; 36] = b"0123456789abcdefghijklmnopqrstuvwxyz";
    let mut reversed = Vec::new();
    // A `u64` has at most 13 base-36 digits.
    for _ in 0..13 {
        let digit = usize::try_from(value % 36).unwrap_or(0);
        reversed.push(DIGITS.get(digit).copied().map_or('0', char::from));
        value /= 36;
        if value == 0 {
            break;
        }
    }
    reversed.iter().rev().collect()
}

/// `generateDiagramId`: `<time>-<six base-36 characters>`. The caller supplies
/// the time and the random bits, `Date.now()` and `Math.random()` in React.
pub fn diagram_id(now_ms: u64, random: u64) -> String {
    let mut digits = base36(random);
    digits.truncate(6);
    format!("{now_ms}-{digits}")
}
