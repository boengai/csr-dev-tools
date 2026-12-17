//! The JSON work of the `json-tools` crate: formatting, key sorting, parse
//! errors and TypeScript types.

mod deep_sort;
mod format;
mod json_to_ts;

pub use deep_sort::{
    NormalizeError, deep_sort_json, get_json_diff_error, normalize_json, normalize_json_within,
};
pub use format::{format_json, get_json_parse_error};
pub use json_to_ts::{JsonToTsOptions, json_to_typescript};
