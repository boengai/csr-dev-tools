//! `main`'s `calculateSubnet`.

use crate::address::{ip_to_binary, ip_to_number, mask_number, number_to_ip};

/// What `main`'s `SubnetResult` holds, each address as dotted text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SubnetResult {
    pub binary_ip: String,
    pub binary_mask: String,
    pub broadcast_address: String,
    pub cidr: String,
    pub first_usable_host: String,
    pub last_usable_host: String,
    pub network_address: String,
    pub prefix_length: u8,
    pub subnet_mask: String,
    pub total_hosts: u64,
    pub wildcard_mask: String,
}

/// `main`'s `calculateSubnet`, for a valid address and a prefix of 0 to 32.
/// A /32 is one host, a /31 has two with no network or broadcast address to
/// give up (RFC 3021), and anything shorter loses those two.
pub fn calculate_subnet(ip: &str, prefix_length: u8) -> SubnetResult {
    let mask = mask_number(prefix_length);
    let address = ip_to_number(ip);
    let network = address & mask;
    let wildcard = !mask;
    // The host bits all set: the same as the network's with them set, and
    // taken from the address so that no bit is ever on in both.
    let broadcast = address | wildcard;

    let (first, last, total_hosts) = match prefix_length {
        32 => (network, network, 1),
        31 => (network, broadcast, 2),
        _ => (
            network.wrapping_add(1),
            broadcast.wrapping_sub(1),
            (1_u64 << (32 - u32::from(prefix_length))) - 2,
        ),
    };

    let network_address = number_to_ip(network);
    let subnet_mask = number_to_ip(mask);
    SubnetResult {
        binary_ip: ip_to_binary(ip),
        binary_mask: ip_to_binary(&subnet_mask),
        broadcast_address: number_to_ip(broadcast),
        cidr: format!("{network_address}/{prefix_length}"),
        first_usable_host: number_to_ip(first),
        last_usable_host: number_to_ip(last),
        network_address,
        prefix_length,
        subnet_mask,
        total_hosts,
        wildcard_mask: number_to_ip(wildcard),
    }
}
