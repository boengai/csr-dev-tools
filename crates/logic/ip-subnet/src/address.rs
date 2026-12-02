//! IPv4 addresses, masks and CIDR text as `main`'s `ip-subnet.ts` reads them.
//! Its checks are hand-written, so they are copied here rather than left to
//! `std::net::Ipv4Addr`: a part with a leading zero is refused, only the digits
//! 0 to 9 count, and nothing is trimmed.

/// One part of a dotted address: one to three ASCII digits with no leading
/// zero, at most 255. `main` refuses an empty part, a part that is not all
/// digits, a leading zero on a longer part, and a number over 255.
fn octet(part: &str) -> Option<u8> {
    let bytes = part.as_bytes();
    if bytes.is_empty() || !bytes.iter().all(u8::is_ascii_digit) {
        return None;
    }
    if bytes.len() > 1 && bytes[0] == b'0' {
        return None;
    }
    // All digits, so only a number over 255, of any length, fails to read.
    part.parse::<u8>().ok()
}

/// `main`'s `validateIpv4` and `ipToNumber` in one step: the address as a
/// number, or `None` for what `main` calls invalid.
pub fn parse_ipv4(ip: &str) -> Option<u32> {
    let mut parts = ip.split('.');
    let mut bytes = [0; 4];
    for byte in &mut bytes {
        *byte = octet(parts.next()?)?;
    }
    parts.next().is_none().then(|| u32::from_be_bytes(bytes))
}

/// `main`'s `validateIpv4`.
pub fn validate_ipv4(ip: &str) -> bool {
    parse_ipv4(ip).is_some()
}

/// `main`'s `validateSubnetMask`: a valid address whose ones all come first.
pub fn validate_subnet_mask(mask: &str) -> bool {
    parse_ipv4(mask).is_some_and(|number| {
        let inverted = !number;
        number == 0 || inverted & inverted.wrapping_add(1) == 0
    })
}

/// `main`'s `validatePrefixLength`: an integer from 0 to 32.
pub fn validate_prefix_length(prefix: f64) -> bool {
    prefix.fract() == 0.0 && (0.0..=32.0).contains(&prefix)
}

/// What `main`'s `parseCidr` gives: the address as typed, and the prefix.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ParsedCidr<'a> {
    pub ip: &'a str,
    pub prefix_length: u8,
}

/// `main`'s `parseCidr`: text of the form `a.b.c.d/n`, split at its slashes
/// and not trimmed. The prefix is all digits, as many as it likes, so `024`
/// is 24, and it reads as a number.
pub fn parse_cidr(input: &str) -> Option<ParsedCidr<'_>> {
    let mut parts = input.split('/');
    let (ip, prefix) = (parts.next()?, parts.next()?);
    if parts.next().is_some() || !validate_ipv4(ip) {
        return None;
    }
    if prefix.is_empty() || !prefix.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    // The digits after the zeros in front: more than two are 100 or more.
    let digits = prefix.trim_start_matches('0');
    if digits.len() > 2 {
        return None;
    }
    let prefix_length = if digits.is_empty() {
        0
    } else {
        digits.parse::<u8>().ok()?
    };
    validate_prefix_length(f64::from(prefix_length)).then_some(ParsedCidr { ip, prefix_length })
}

/// The mask of a prefix as a number: that many ones first. `main` shifts
/// `~0`, which it leaves out for 0.
pub(crate) fn mask_number(prefix: u8) -> u32 {
    u32::MAX
        .checked_shl(32 - u32::from(prefix.min(32)))
        .unwrap_or(0)
}

/// `main`'s `numberToIp`.
pub fn number_to_ip(number: u32) -> String {
    let [a, b, c, d] = number.to_be_bytes();
    format!("{a}.{b}.{c}.{d}")
}

/// `main`'s `ipToNumber`, for an address that is valid. One that is not reads as 0.
pub fn ip_to_number(ip: &str) -> u32 {
    parse_ipv4(ip).unwrap_or(0)
}

/// `main`'s `prefixToMask`.
pub fn prefix_to_mask(prefix: u8) -> String {
    number_to_ip(mask_number(prefix))
}

/// `main`'s `maskToPrefix`: the ones before the first zero, for a mask that is valid.
pub fn mask_to_prefix(mask: &str) -> u8 {
    // At most 32.
    u8::try_from(ip_to_number(mask).leading_ones()).unwrap_or(32)
}

/// `main`'s `ipToBinary`: each part as eight bits, for an address that is valid.
pub fn ip_to_binary(ip: &str) -> String {
    let [a, b, c, d] = ip_to_number(ip).to_be_bytes();
    format!("{a:08b}.{b:08b}.{c:08b}.{d:08b}")
}
