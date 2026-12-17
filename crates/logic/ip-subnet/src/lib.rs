//! IP Subnet Calculator's arithmetic: `main`'s `src/utils/ip-subnet.ts`, the
//! handlers of `IpSubnetCalculator.tsx` that rewrite its boxes, and the
//! writing of its result. The address checks are `main`'s own, not
//! `std::net`'s, so that what is refused is the same set.

mod address;
mod display;
mod input;
mod subnet;

pub use address::{
    ParsedCidr, ip_to_binary, ip_to_number, mask_to_prefix, number_to_ip, parse_cidr, parse_ipv4,
    prefix_to_mask, validate_ipv4, validate_prefix_length, validate_subnet_mask,
};
pub use display::{bits_note, group_digits, split_binary};
pub use input::{Computation, DEFAULT_CIDR, Error, Input, Mode};
pub use subnet::{SubnetResult, calculate_subnet};

#[cfg(test)]
mod tests;
