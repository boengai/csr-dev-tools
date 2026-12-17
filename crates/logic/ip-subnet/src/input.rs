//! The three boxes of `main`'s `IpSubnetCalculator.tsx` and what they say:
//! its `computeSubnet`, and the two handlers that rewrite the boxes, mode
//! change and preset.

use logic_aspect_ratio::trim_js;

use crate::address::{
    mask_to_prefix, parse_cidr, parse_ipv4, prefix_to_mask, validate_ipv4, validate_subnet_mask,
};
use crate::subnet::{SubnetResult, calculate_subnet};

/// What the Tool starts with in the CIDR box, and the address a preset uses
/// when the boxes hold none.
pub const DEFAULT_CIDR: &str = "192.168.1.0/24";
const DEFAULT_IP: &str = "192.168.1.0";

/// Which boxes are in use: `main`'s `InputMode`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mode {
    #[default]
    Cidr,
    IpMask,
}

impl Mode {
    /// The value `main`'s tab has: `cidr` and `ip-mask`.
    pub const fn value(self) -> &'static str {
        match self {
            Self::Cidr => "cidr",
            Self::IpMask => "ip-mask",
        }
    }

    pub fn from_value(value: &str) -> Option<Self> {
        match value {
            "cidr" => Some(Self::Cidr),
            "ip-mask" => Some(Self::IpMask),
            _ => None,
        }
    }
}

/// Why there is no result: the message `main` shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    InvalidCidr,
    InvalidAddress,
    InvalidMask,
}

impl Error {
    pub const fn message(self) -> &'static str {
        match self {
            Self::InvalidCidr => "Invalid CIDR notation — expected format: x.x.x.x/y",
            Self::InvalidAddress => "Invalid IPv4 address",
            Self::InvalidMask => "Invalid subnet mask — mask must be contiguous",
        }
    }
}

/// What `main`'s `computeSubnet` gives for the boxes: nothing to say yet, an
/// error, or a result.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Computation {
    Empty,
    Invalid(Error),
    Subnet(Box<SubnetResult>),
}

impl Computation {
    pub const fn error(&self) -> Option<Error> {
        match self {
            Self::Invalid(error) => Some(*error),
            _ => None,
        }
    }

    pub fn result(&self) -> Option<&SubnetResult> {
        match self {
            Self::Subnet(result) => Some(result),
            _ => None,
        }
    }
}

/// The boxes as typed, and the mode that says which of them count: `main`'s
/// `SubnetComputeInput`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Input {
    pub cidr: String,
    pub ip: String,
    pub mask: String,
    pub mode: Mode,
}

impl Default for Input {
    fn default() -> Self {
        Self {
            cidr: DEFAULT_CIDR.to_owned(),
            ip: String::new(),
            mask: String::new(),
            mode: Mode::Cidr,
        }
    }
}

fn is_blank(text: &str) -> bool {
    trim_js(text).is_empty()
}

impl Input {
    /// `main`'s `computeSubnet`. Blank boxes are not an error, and the text is
    /// read as typed, with no trim.
    pub fn compute(&self) -> Computation {
        match self.mode {
            Mode::Cidr => {
                if is_blank(&self.cidr) {
                    return Computation::Empty;
                }
                match parse_cidr(&self.cidr) {
                    Some(parsed) => Computation::Subnet(Box::new(calculate_subnet(
                        parsed.ip,
                        parsed.prefix_length,
                    ))),
                    None => Computation::Invalid(Error::InvalidCidr),
                }
            }
            Mode::IpMask => {
                if is_blank(&self.ip) && is_blank(&self.mask) {
                    return Computation::Empty;
                }
                if parse_ipv4(&self.ip).is_none() {
                    return Computation::Invalid(Error::InvalidAddress);
                }
                if !validate_subnet_mask(&self.mask) {
                    return Computation::Invalid(Error::InvalidMask);
                }
                Computation::Subnet(Box::new(calculate_subnet(
                    &self.ip,
                    mask_to_prefix(&self.mask),
                )))
            }
        }
    }

    /// `main`'s `handleModeChange`: the other mode's boxes are filled from the
    /// result there is now, when there is one.
    #[must_use]
    pub fn switched_to(&self, mode: Mode) -> Self {
        let mut next = Self {
            mode,
            ..self.clone()
        };
        match (mode, self.compute()) {
            (Mode::Cidr, Computation::Subnet(result)) => next.cidr = result.cidr,
            (Mode::IpMask, Computation::Subnet(result)) => {
                next.ip = result.network_address;
                next.mask = result.subnet_mask;
            }
            _ => {}
        }
        next
    }

    /// `main`'s `handlePreset`: the prefix of a preset goes on the address in
    /// the boxes, or on 192.168.1.0 when there is none that is valid.
    #[must_use]
    pub fn with_prefix(&self, prefix: u8) -> Self {
        let mut next = self.clone();
        match self.mode {
            Mode::Cidr => {
                let ip = parse_cidr(&self.cidr).map_or(DEFAULT_IP, |parsed| parsed.ip);
                next.cidr = format!("{ip}/{prefix}");
            }
            Mode::IpMask => {
                // An address that is only spaces is kept, and refused below.
                let ip = if self.ip.is_empty() {
                    DEFAULT_IP
                } else {
                    &self.ip
                };
                if validate_ipv4(ip) {
                    ip.clone_into(&mut next.ip);
                }
                next.mask = prefix_to_mask(prefix);
            }
        }
        next
    }
}
