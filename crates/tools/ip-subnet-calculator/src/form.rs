//! How each thing the visitor does changes what the Tool holds: the handlers
//! of `main`'s `IpSubnetCalculator.tsx`, apart from the drawing. The rewrites
//! themselves are `logic-ip-subnet`'s.

use logic_ip_subnet::{Input, Mode};

/// The presets, in the order `main` lists them.
pub(crate) const PRESETS: [u8; 11] = [8, 16, 24, 25, 26, 27, 28, 29, 30, 31, 32];

/// Something the visitor did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Edit {
    /// The CIDR box was typed in.
    Cidr(String),
    /// The address box was typed in.
    Ip(String),
    /// The mask box was typed in.
    Mask(String),
    /// The other tab was picked.
    Mode(Mode),
    /// A preset prefix was pressed.
    Preset(u8),
}

impl Edit {
    /// What the boxes are after this, from what they are before.
    pub(crate) fn apply(self, input: &Input) -> Input {
        match self {
            Self::Cidr(cidr) => Input {
                cidr,
                ..input.clone()
            },
            Self::Ip(ip) => Input {
                ip,
                ..input.clone()
            },
            Self::Mask(mask) => Input {
                mask,
                ..input.clone()
            },
            Self::Mode(mode) => input.switched_to(mode),
            Self::Preset(prefix) => input.with_prefix(prefix),
        }
    }
}

#[cfg(test)]
mod tests;
