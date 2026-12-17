//! What `corpus.json` holds, as the differential test reads it.

use std::collections::HashMap;

use serde::Deserialize;

#[derive(Deserialize)]
pub(super) struct Corpus {
    pub(super) now: i64,
    pub(super) answers: HashMap<String, Answer>,
    pub(super) parse: Vec<Parse>,
    pub(super) convert: Vec<Convert>,
    pub(super) compute: Vec<Compute>,
    pub(super) list: List,
    pub(super) index: Vec<Indexed>,
    pub(super) search: Vec<Search>,
    pub(super) offsets: Vec<Offset>,
    pub(super) initial: Vec<Initial>,
    pub(super) cities: Vec<City>,
}

#[derive(Deserialize)]
pub(super) struct Answer {
    pub(super) time: [u32; 6],
    pub(super) bc: bool,
    pub(super) abbreviation: String,
    pub(super) offset: String,
}

#[derive(Deserialize)]
pub(super) struct Parse {
    pub(super) date: String,
    pub(super) time: String,
    pub(super) zone: String,
    // The moment, or `None` for the `null` `main` gives.
    pub(super) value: Option<i64>,
    pub(super) error: Option<String>,
    // What this port answers where `main` answers wrongly.
    pub(super) fixed: Option<Fixed<i64>>,
}

// What this port answers instead of `main`: a value, or the reason there is none.
#[derive(Deserialize)]
pub(super) struct Fixed<T> {
    pub(super) value: Option<T>,
    pub(super) error: Option<String>,
}

#[derive(Deserialize)]
pub(super) struct Convert {
    pub(super) ms: i64,
    pub(super) zone: String,
    pub(super) value: Option<Converted>,
    pub(super) error: Option<String>,
    pub(super) fixed: Option<Fixed<Converted>>,
}

#[derive(Deserialize)]
pub(super) struct Converted {
    pub(super) abbreviation: String,
    pub(super) date: String,
    pub(super) offset: String,
    pub(super) time: String,
    pub(super) timezone: String,
}

#[derive(Deserialize)]
pub(super) struct Compute {
    pub(super) source: String,
    #[serde(rename = "sourceTz")]
    pub(super) source_tz: String,
    pub(super) targets: Vec<String>,
    pub(super) value: Option<Vec<Line>>,
    pub(super) error: Option<String>,
    pub(super) fixed: Option<Fixed<Vec<Line>>>,
}

#[derive(Deserialize)]
pub(super) struct Line {
    pub(super) label: String,
    pub(super) value: String,
}

#[derive(Deserialize)]
pub(super) struct List {
    pub(super) supported: Vec<String>,
    pub(super) ids: Vec<String>,
}

#[derive(Deserialize)]
pub(super) struct Indexed {
    pub(super) id: String,
    pub(super) abbreviation: String,
    pub(super) city: String,
    pub(super) label: String,
    pub(super) offset: String,
    #[serde(rename = "offsetMinutes")]
    pub(super) offset_minutes: i32,
    pub(super) region: String,
    pub(super) tokens: Vec<String>,
}

#[derive(Deserialize)]
pub(super) struct Search {
    pub(super) query: String,
    pub(super) ids: Vec<String>,
}

#[derive(Deserialize)]
pub(super) struct Offset {
    pub(super) text: String,
    pub(super) minutes: i32,
}

#[derive(Deserialize)]
pub(super) struct Initial {
    pub(super) local: String,
    pub(super) targets: Vec<String>,
}

#[derive(Deserialize)]
pub(super) struct City {
    pub(super) id: String,
    pub(super) city: String,
}

pub(super) fn corpus() -> Corpus {
    serde_json::from_str(include_str!("../../../tests/javascript/corpus.json")).unwrap()
}
