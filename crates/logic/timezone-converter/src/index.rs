//! The list of zones a person searches: `getTimezoneList`,
//! `parseOffsetToMinutes`, `buildTimezoneIndex` and `searchTimezones`.

use crate::{Name, Zones, city_of};

/// A zone as the list holds it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub abbreviation: String,
    /// The last part of the id, its underscores spaces: `New York`.
    pub city: String,
    pub id: String,
    /// `New York (EST, GMT-05:00)`.
    pub label: String,
    pub offset: String,
    pub offset_minutes: i32,
    /// The first part of the id: `America`.
    pub region: String,
    /// What a search looks at, all lower case.
    pub search_tokens: Vec<String>,
}

/// `getTimezoneList`: the zones the browser supports, with `UTC` among them
/// (some browsers leave it out), in alphabetical order.
pub fn zone_list(mut supported: Vec<String>) -> Vec<String> {
    if !supported.iter().any(|zone| zone == "UTC") {
        supported.push("UTC".to_owned());
    }
    supported.sort();
    supported
}

/// `parseOffsetToMinutes`: `GMT+05:30` is 330, `GMT-08:00` is -480, and `GMT`
/// and `UTC` are 0, as is anything else.
pub fn parse_offset_to_minutes(offset: &str) -> i32 {
    let Some(rest) = offset
        .strip_prefix("GMT")
        .or_else(|| offset.strip_prefix("UTC"))
    else {
        return 0;
    };
    let (sign, clock) = match (rest.strip_prefix('+'), rest.strip_prefix('-')) {
        (Some(clock), _) => (1, clock),
        (_, Some(clock)) => (-1, clock),
        _ => return 0,
    };
    let two = |text: &str| {
        if text.len() == 2 && text.bytes().all(|byte| byte.is_ascii_digit()) {
            text.parse::<i32>().ok()
        } else {
            None
        }
    };
    match clock.split_once(':') {
        Some((hours, minutes)) => match (two(hours), two(minutes)) {
            (Some(hours), Some(minutes)) => sign * (hours * 60 + minutes),
            _ => 0,
        },
        None => 0,
    }
}

/// `buildTimezoneIndex`: an entry for each id, as `ms` names its zone, by
/// offset from the west to the east and, within an offset, in the order given.
pub fn build_index(ids: Vec<String>, ms: i64, zones: &impl Zones) -> Vec<Entry> {
    let mut entries: Vec<Entry> = ids.into_iter().map(|id| entry(id, ms, zones)).collect();
    entries.sort_by_key(|entry| entry.offset_minutes);
    entries
}

fn entry(id: String, ms: i64, zones: &impl Zones) -> Entry {
    let Name {
        abbreviation,
        offset,
    } = zones.name(&id, ms).unwrap_or(Name {
        abbreviation: String::new(),
        offset: "GMT".to_owned(),
    });
    let city = city_of(&id);
    let region = id.split('/').next().unwrap_or(&id).to_owned();
    let search_tokens = [region.to_lowercase()]
        .into_iter()
        .chain(city.to_lowercase().split(' ').map(str::to_owned))
        .chain([abbreviation.to_lowercase(), offset.to_lowercase()])
        .collect();
    Entry {
        label: format!("{city} ({abbreviation}, {offset})"),
        offset_minutes: parse_offset_to_minutes(&offset),
        abbreviation,
        city,
        id,
        offset,
        region,
        search_tokens,
    }
}

/// Whether `query` finds an entry with these tokens: each word of it, in lower
/// case, is part of a token. A blank query finds every entry.
pub fn matches(query: &str, tokens: &[String]) -> bool {
    query
        .to_lowercase()
        .split_whitespace()
        .all(|word| tokens.iter().any(|token| token.contains(word)))
}

/// `searchTimezones`: the entries `query` finds, in the order of the index.
pub fn search<'a>(query: &str, index: &'a [Entry]) -> Vec<&'a Entry> {
    index
        .iter()
        .filter(|entry| matches(query, &entry.search_tokens))
        .collect()
}
