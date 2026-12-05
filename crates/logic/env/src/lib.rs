//! `.env` text as a JSON object or as YAML, and a JSON object as `.env` text, as
//! `main`'s `src/utils/env.ts` does it, except where `main` loses data (#747): a
//! quoted value that spans lines, a key with `=`, a backslash or quote through a
//! round trip, and a YAML scalar that reads as another type. Text goes in and
//! text comes out, and an error is its message. `main` runs on JavaScript objects, whose keys that read as an
//! array index come before every other key, so [`order`] does the same.

mod order;
mod parse;
mod quoted;
mod text;
mod write;
mod yaml;

pub use parse::{Parsed, parse_env};
pub use write::{json_to_env, mapping_to_env};

use serde_json::{Map, Value};

/// A conversion of a `.env` source: its text, and what is wrong with the
/// lines it could not read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Converted {
    pub text: String,
    pub warnings: Vec<String>,
}

/// The `.env` source as a JSON object, written with 2-space indentation.
pub fn env_to_json(input: &str) -> Result<Converted, String> {
    let (object, warnings) = object_of(input)?;
    let text = serde_json::to_string_pretty(&object).map_err(|error| error.to_string())?;
    Ok(Converted { text, warnings })
}

/// The `.env` source as a JSON object on one line.
pub fn env_to_compact_json(input: &str) -> Result<Converted, String> {
    let (object, warnings) = object_of(input)?;
    let text = serde_json::to_string(&object).map_err(|error| error.to_string())?;
    Ok(Converted { text, warnings })
}

/// The `.env` source as block YAML, each value quoted unless YAML reads it as
/// the same text.
pub fn env_to_yaml(input: &str) -> Result<Converted, String> {
    let (object, warnings) = object_of(input)?;
    let Value::Object(map) = &object else {
        return Err("Input must be a .env source".to_owned());
    };
    let entries: Vec<_> = map.iter().collect();
    Ok(Converted {
        text: yaml::write(&entries)?,
        warnings,
    })
}

/// Each key with its value, a repeated key keeping the place of its first line
/// and the value of its last.
fn object_of(input: &str) -> Result<(Value, Vec<String>), String> {
    let Parsed { entries, warnings } = parse_env(input)?;
    let mut object = Map::new();
    for (key, value) in entries {
        object.insert(key, Value::String(value));
    }
    let ordered = order::as_javascript(object.into_iter().collect());
    Ok((Value::Object(ordered.into_iter().collect()), warnings))
}

#[cfg(test)]
mod tests;
