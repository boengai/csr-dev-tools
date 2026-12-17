//! The corpus's shapes: what `corpus.mjs` writes, as the test reads it.

use logic_ip_subnet::{Input, Mode, SubnetResult};
use serde::Deserialize;
use serde_json::Value;

#[derive(Deserialize)]
pub(super) struct Address {
    pub(super) input: String,
    pub(super) valid: bool,
    pub(super) number: Option<u32>,
    pub(super) binary: Option<String>,
}

#[derive(Deserialize)]
pub(super) struct Mask {
    pub(super) input: String,
    pub(super) valid: bool,
    pub(super) prefix: Option<u8>,
}

#[derive(Deserialize)]
pub(super) struct PrefixCase {
    pub(super) prefix: Value,
    pub(super) valid: bool,
}

#[derive(Deserialize)]
pub(super) struct MaskOf {
    pub(super) prefix: u8,
    pub(super) mask: String,
}

#[derive(Deserialize)]
pub(super) struct Number {
    pub(super) number: u32,
    pub(super) ip: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Parsed {
    pub(super) ip: String,
    pub(super) prefix_length: u8,
}

#[derive(Deserialize)]
pub(super) struct CidrCase {
    pub(super) input: String,
    pub(super) parsed: Option<Parsed>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Expected {
    pub(super) binary_ip: String,
    pub(super) binary_mask: String,
    pub(super) broadcast_address: String,
    pub(super) cidr: String,
    pub(super) first_usable_host: String,
    pub(super) last_usable_host: String,
    pub(super) network_address: String,
    pub(super) prefix_length: u8,
    pub(super) subnet_mask: String,
    pub(super) total_hosts: u64,
    pub(super) wildcard_mask: String,
}

impl Expected {
    pub(super) fn matches(&self, result: &SubnetResult) -> bool {
        self.binary_ip == result.binary_ip
            && self.binary_mask == result.binary_mask
            && self.broadcast_address == result.broadcast_address
            && self.cidr == result.cidr
            && self.first_usable_host == result.first_usable_host
            && self.last_usable_host == result.last_usable_host
            && self.network_address == result.network_address
            && self.prefix_length == result.prefix_length
            && self.subnet_mask == result.subnet_mask
            && self.total_hosts == result.total_hosts
            && self.wildcard_mask == result.wildcard_mask
    }
}

#[derive(Deserialize)]
pub(super) struct Calculation {
    pub(super) ip: String,
    pub(super) prefix: u8,
    #[serde(flatten)]
    pub(super) subnet: Expected,
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Boxes {
    pub(super) cidr_input: String,
    pub(super) ip_input: String,
    pub(super) mask_input: String,
    pub(super) mode: String,
}

impl Boxes {
    pub(super) fn input(&self) -> Input {
        Input {
            cidr: self.cidr_input.clone(),
            ip: self.ip_input.clone(),
            mask: self.mask_input.clone(),
            mode: Mode::from_value(&self.mode).unwrap_or_default(),
        }
    }

    pub(super) fn is(&self, input: &Input) -> bool {
        self.input() == *input
    }
}

#[derive(Deserialize)]
pub(super) struct Output {
    pub(super) error: String,
    pub(super) result: Option<Expected>,
}

#[derive(Deserialize)]
pub(super) struct Compute {
    pub(super) inputs: Boxes,
    pub(super) output: Output,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Transition {
    pub(super) inputs: Boxes,
    pub(super) to_cidr: Boxes,
    pub(super) to_ip_mask: Boxes,
}

#[derive(Deserialize)]
pub(super) struct Preset {
    pub(super) inputs: Boxes,
    pub(super) prefix: u8,
    pub(super) after: Boxes,
}

#[derive(Deserialize)]
pub(super) struct Binary {
    pub(super) ip: String,
    pub(super) prefix: u8,
    pub(super) parts: (String, String),
}

#[derive(Deserialize)]
pub(super) struct Count {
    pub(super) count: u64,
    pub(super) text: String,
}

#[derive(Deserialize)]
pub(super) struct Corpus {
    pub(super) addresses: Vec<Address>,
    pub(super) masks: Vec<Mask>,
    pub(super) prefixes: Vec<PrefixCase>,
    #[serde(rename = "maskOf")]
    pub(super) mask_of: Vec<MaskOf>,
    pub(super) numbers: Vec<Number>,
    pub(super) cidrs: Vec<CidrCase>,
    pub(super) calculations: Vec<Calculation>,
    pub(super) boxes: Vec<Compute>,
    pub(super) transitions: Vec<Transition>,
    pub(super) presets: Vec<Preset>,
    pub(super) binaries: Vec<Binary>,
    pub(super) counts: Vec<Count>,
}
