//! ENV File Converter, `main`'s `src/components/feature/data/EnvFileConverter.tsx`:
//! a `.env` file as JSON or as YAML, and a JSON object or a YAML mapping as a
//! `.env` file. It saves its mode, and each mode's source.
//!
//! A line of a `.env` source that is neither `KEY=value` nor blank nor a
//! comment is no entry. `main` says so in a notice beside the output, all of
//! them in one line, joined by `; `. When a JSON or YAML source does not parse,
//! the codec shell names the failure `Invalid JSON: <reason>` or
//! `Invalid YAML: <reason>`; any other message flows through as it is.

use logic_env::{Converted, env_to_compact_json, env_to_json, json_to_env, mapping_to_env};
use logic_json_tools::get_json_parse_error;
use logic_parsers::{get_yaml_parse_error, json_to_yaml, yaml_to_json};
use registry::{StorageKey, ToolKey};
use ui::entry::{Codec, ToolEntry, ToolView};
use ui::shells::codec::{CodecProps, Noted, NotedMode};

pub static ENTRY: ToolEntry<Codec> = ui::tool_entry!(
    EnvFileConverter,
    extern "env_file_converter" fn EnvFileConverterEntry() -> ToolView<Codec>
);

/// Each mode's conversion warns, even the two that never do.
const MODES: &[NotedMode] = &[
    NotedMode {
        key: "env-to-json",
        label: ".env → JSON",
        source_label: ".env Input",
        source_placeholder: "DATABASE_URL=postgres://localhost:5432/mydb\nAPI_KEY=\"sk-abc123\"\n# Comment line",
        result_label: "JSON Output",
        result_placeholder: "Paste a .env file to convert it to JSON",
        source_key: Some(StorageKey::ENV_TO_JSON_SOURCE),
        convert: env_to_json_text,
    },
    NotedMode {
        key: "env-to-yaml",
        label: ".env → YAML",
        source_label: ".env Input",
        source_placeholder: "DATABASE_URL=postgres://localhost:5432/mydb\nAPI_KEY=\"sk-abc123\"",
        result_label: "YAML Output",
        result_placeholder: "Paste a .env file to convert it to YAML",
        source_key: Some(StorageKey::ENV_TO_YAML_SOURCE),
        convert: env_to_yaml_text,
    },
    NotedMode {
        key: "json-to-env",
        label: "JSON → .env",
        source_label: "JSON Input",
        source_placeholder: "{\n  \"DATABASE_URL\": \"postgres://localhost:5432/mydb\"\n}",
        result_label: ".env Output",
        result_placeholder: "Paste JSON to convert it to .env",
        source_key: Some(StorageKey::JSON_TO_ENV_SOURCE),
        convert: json_to_env_text,
    },
    NotedMode {
        key: "yaml-to-env",
        label: "YAML → .env",
        source_label: "YAML Input",
        source_placeholder: "DATABASE_URL: postgres://localhost:5432/mydb\nAPI_KEY: sk-abc123",
        result_label: ".env Output",
        result_placeholder: "Paste YAML to convert it to .env",
        source_key: Some(StorageKey::YAML_TO_ENV_SOURCE),
        convert: yaml_to_env_text,
    },
];

/// How far the JSON that a YAML mapping is read as is indented. `main` reads it
/// back at once, so only its meaning counts, and any indent is the same to it;
/// none keeps a deeply nested value from costing a level of spaces for each
/// line it is on.
const INDENT: u32 = 0;

#[expect(non_snake_case, reason = "ADR-0035 §7 names the entry so")]
fn EnvFileConverterEntry((): ()) -> ToolView<Codec> {
    ToolView::codec_noted(CodecProps {
        description: Some(ToolKey::EnvFileConverter.tool().description),
        mode_key: StorageKey::ENV_FILE_CONVERTER_MODE,
        modes: MODES,
    })
}

/// The `.env` source as JSON, and what is wrong with its lines.
fn env_to_json_text(source: &str) -> Result<Noted, String> {
    env_to_json(source).map(noted)
}

/// The `.env` source as block YAML, and what is wrong with its lines.
fn env_to_yaml_text(source: &str) -> Result<Noted, String> {
    let Converted { text, warnings } = env_to_compact_json(source)?;
    json_to_yaml(&text).map(|yaml| {
        noted(Converted {
            text: yaml,
            warnings,
        })
    })
}

/// The JSON object as `.env` text.
fn json_to_env_text(source: &str) -> Result<Noted, String> {
    json_to_env(source)
        .map(without_notices)
        .map_err(|error| narrate(get_json_parse_error(source), "JSON", error))
}

/// The YAML mapping as `.env` text.
fn yaml_to_env_text(source: &str) -> Result<Noted, String> {
    yaml_to_json(source, INDENT)
        .map_err(not_a_mapping)
        .and_then(|json| mapping_to_env(&json))
        .map(without_notices)
        .map_err(|error| narrate(get_yaml_parse_error(source), "YAML", error))
}

/// What `main` says when `yaml_to_json` fails: the source is not a mapping, but
/// a mapping whose JSON is over the output limit is valid YAML, so that error is
/// kept to say what failed.
fn not_a_mapping(error: String) -> String {
    if error.to_lowercase().contains("too large") {
        error
    } else {
        "Input must be a YAML mapping".to_owned()
    }
}

/// The warnings as `main` shows them: one notice, if there are any.
fn noted(Converted { text, warnings }: Converted) -> Noted {
    let notices = if warnings.is_empty() {
        Vec::new()
    } else {
        vec![warnings.join("; ")]
    };
    Noted { text, notices }
}

fn without_notices(text: String) -> Noted {
    Noted {
        text,
        notices: Vec::new(),
    }
}

/// `Invalid <format>: <reason>` when the source does not parse, else the
/// conversion's own message.
fn narrate(parse_error: Option<String>, format: &str, error: String) -> String {
    parse_error.map_or(error, |reason| format!("Invalid {format}: {reason}"))
}

#[cfg(test)]
mod tests;
