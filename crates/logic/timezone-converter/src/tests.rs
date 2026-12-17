//! Every case of `src/utils/timezone-converter.spec.ts`, and the rest of what
//! the Tool's helpers do.

mod fake;
mod javascript;
mod list;
mod moments;
mod reading;
mod repeated;
mod tool;

use fake::{Fake, utc_fields};

use crate::{
    DEFAULT_TARGETS, INVALID, Local, build_index, city_of, compute, convert, format_now,
    initial_targets, parse_date_time, parse_offset_to_minutes, search, zone_list,
};

fn ids(list: &[&str]) -> Vec<String> {
    list.iter().map(|&id| id.to_owned()).collect()
}

// A noon of the winter and the summer, to read a zone's offset in each.
const JAN_15_2024_NOON: i64 = 1_705_320_000_000;
const JUL_15_2024_NOON: i64 = 1_721_044_800_000;
