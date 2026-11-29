//! The CSV work of the `csv` crate: JSON to CSV, CSV to JSON and the CSV parse
//! error.

mod parser;
mod writer;

pub use parser::validate_csv;
pub use writer::{csv_to_json, json_to_csv};
