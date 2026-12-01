//! Chmod Calculator's conversions, `main`'s `src/utils/chmod-calculator.ts`:
//! between the three permission sets of a file and its octal and symbolic
//! forms.

/// What one of owner, group and other may do.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Permission {
    pub read: bool,
    pub write: bool,
    pub execute: bool,
}

/// Who a [`Permission`] is for, in the order a mode lists them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Group {
    Owner,
    Group,
    Other,
}

impl Group {
    pub const ALL: [Self; 3] = [Self::Owner, Self::Group, Self::Other];

    /// The key `main` gives it: lower case.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Owner => "owner",
            Self::Group => "group",
            Self::Other => "other",
        }
    }
}

/// One thing a [`Permission`] allows, in the order a mode lists them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bit {
    Read,
    Write,
    Execute,
}

impl Bit {
    pub const ALL: [Self; 3] = [Self::Read, Self::Write, Self::Execute];

    /// The key `main` gives it: lower case.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Read => "read",
            Self::Write => "write",
            Self::Execute => "execute",
        }
    }
}

/// A file's mode: a [`Permission`] for each of owner, group and other.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ChmodState {
    pub owner: Permission,
    pub group: Permission,
    pub other: Permission,
}

impl ChmodState {
    pub const fn permission(&self, group: Group) -> &Permission {
        match group {
            Group::Owner => &self.owner,
            Group::Group => &self.group,
            Group::Other => &self.other,
        }
    }

    pub const fn allows(&self, group: Group, bit: Bit) -> bool {
        let permission = self.permission(group);
        match bit {
            Bit::Read => permission.read,
            Bit::Write => permission.write,
            Bit::Execute => permission.execute,
        }
    }

    /// The same mode with one permission flipped, as `main`'s grid does.
    #[must_use]
    pub const fn toggled(mut self, group: Group, bit: Bit) -> Self {
        let permission = match group {
            Group::Owner => &mut self.owner,
            Group::Group => &mut self.group,
            Group::Other => &mut self.other,
        };
        let flag = match bit {
            Bit::Read => &mut permission.read,
            Bit::Write => &mut permission.write,
            Bit::Execute => &mut permission.execute,
        };
        *flag = !*flag;
        self
    }
}

const READ_BIT: u8 = 4;
const WRITE_BIT: u8 = 2;
const EXECUTE_BIT: u8 = 1;

/// `4` for read, `2` for write and `1` for execute, added.
pub const fn permission_to_digit(permission: Permission) -> u8 {
    (if permission.read { READ_BIT } else { 0 })
        + (if permission.write { WRITE_BIT } else { 0 })
        + (if permission.execute { EXECUTE_BIT } else { 0 })
}

/// The permission a digit's bits give. As `main` reads bits, a digit above 7
/// has its higher bits ignored.
pub const fn digit_to_permission(digit: u8) -> Permission {
    Permission {
        read: digit & READ_BIT != 0,
        write: digit & WRITE_BIT != 0,
        execute: digit & EXECUTE_BIT != 0,
    }
}

/// Exactly three digits, each from 0 to 7.
pub fn is_valid_octal(input: &str) -> bool {
    input.len() == 3 && input.bytes().all(|byte| matches!(byte, b'0'..=b'7'))
}

/// Exactly nine characters: `r` or `-`, `w` or `-`, `x` or `-`, three times.
pub fn is_valid_symbolic(input: &str) -> bool {
    const SLOTS: [u8; 3] = *b"rwx";
    input.len() == 9
        && input
            .bytes()
            .enumerate()
            .all(|(at, byte)| byte == b'-' || byte == SLOTS[at % 3])
}

/// The mode an octal string gives, or `None` when it is not valid.
pub fn octal_to_state(octal: &str) -> Option<ChmodState> {
    if !is_valid_octal(octal) {
        return None;
    }
    // The ASCII digits `0` to `7` carry their value in their low three bits.
    let mut digits = octal.bytes().map(|byte| digit_to_permission(byte & 0b111));
    Some(ChmodState {
        owner: digits.next()?,
        group: digits.next()?,
        other: digits.next()?,
    })
}

pub fn state_to_octal(state: &ChmodState) -> String {
    Group::ALL
        .into_iter()
        .map(|group| permission_to_digit(*state.permission(group)).to_string())
        .collect()
}

/// The mode a symbolic string gives, or `None` when it is not valid.
pub fn symbolic_to_state(symbolic: &str) -> Option<ChmodState> {
    if !is_valid_symbolic(symbolic) {
        return None;
    }
    let mut sets = symbolic
        .as_bytes()
        .as_chunks::<3>()
        .0
        .iter()
        .map(|[read, write, execute]| Permission {
            read: *read == b'r',
            write: *write == b'w',
            execute: *execute == b'x',
        });
    Some(ChmodState {
        owner: sets.next()?,
        group: sets.next()?,
        other: sets.next()?,
    })
}

pub fn state_to_symbolic(state: &ChmodState) -> String {
    Group::ALL
        .into_iter()
        .flat_map(|group| Bit::ALL.into_iter().map(move |bit| (group, bit)))
        .map(|(group, bit)| {
            if state.allows(group, bit) {
                match bit {
                    Bit::Read => 'r',
                    Bit::Write => 'w',
                    Bit::Execute => 'x',
                }
            } else {
                '-'
            }
        })
        .collect()
}

/// `read, write`, or `none` for a permission that allows nothing.
fn describe_permission(state: &ChmodState, group: Group) -> String {
    let allowed: Vec<&str> = Bit::ALL
        .into_iter()
        .filter(|bit| state.allows(group, *bit))
        .map(Bit::name)
        .collect();
    if allowed.is_empty() {
        "none".to_owned()
    } else {
        allowed.join(", ")
    }
}

/// `Owner: read, write, execute | Group: read, execute | Other: read, execute`.
pub fn state_to_description(state: &ChmodState) -> String {
    format!(
        "Owner: {} | Group: {} | Other: {}",
        describe_permission(state, Group::Owner),
        describe_permission(state, Group::Group),
        describe_permission(state, Group::Other),
    )
}

#[cfg(test)]
mod tests;
