//! The differential test: Protobuf to JSON's logic against what `main`'s page
//! answered in Node over `javascript/corpus.json`. `javascript/corpus.mjs`
//! writes the corpus, from the schemas in `javascript/cases.mjs` (written by
//! hand, cut off partway, mutated, and templates too big to keep, which `big`
//! builds again). The expected answers are those of `main`'s `parsers` wasm at
//! `6d4fe8c5` and its `src/utils/protobuf-to-json.ts`.
//!
//! A case passes when both read the schema the same way (the same error and
//! line, or the same entries) and show the same text for each entry. The cases
//! where the two part are in `DIFFERENCES`, each with the reason, and the test
//! fails unless that list is exactly the cases that differ, so a difference
//! cannot be added or fixed unseen.

#![cfg(test)]

use std::cmp::Ordering;
use std::collections::BTreeMap;

use logic_parsers::{Entry, EntryKind, detail, entries, read_schema};
use serde::Deserialize;
use serde_json::Value;

#[path = "javascript/big.rs"]
mod big;

#[derive(Deserialize)]
struct Case {
    name: String,
    source: Option<String>,
    template: Option<String>,
    n: Option<usize>,
    expected: Value,
}

/// `main` shows the sample of a message through the wasm module, as JSON text:
/// it reads the schema back from that text, which has a limit of 128 levels
/// that a message nested 64 deep passes (two levels each).
const JSON_HOP: &str =
    "main passes the schema to the wasm as JSON, which stops at 64 nested messages";

/// `main`'s page lays the sample out with `Array.push(...lines)`, which runs
/// out of stack past about 100,000 lines, and fails to show the sample.
const SPREAD: &str = "main runs out of stack laying out a sample of over 100,000 lines";

/// A sample follows a chain of messages 128 levels deep, as nesting is
/// everywhere else in the crate; `main` follows it until its stack ends.
const CHAIN: &str = "a chain of messages is followed to 128 levels, not until the stack ends";

/// The cases where Protobuf to JSON and `main` answer differently, and why.
const DIFFERENCES: &[(&str, &str)] = &[
    ("same short name in two scopes", SAME_NAME),
    ("nest 10", SAME_NAME),
    ("nest 100", JSON_HOP),
    ("nest 128", JSON_HOP),
    ("fan 16", SPREAD),
    ("fan 25", SPREAD),
    ("chain 129", CHAIN),
    ("chain 200", CHAIN),
    ("chain 1000", CHAIN),
    ("chain 3000", CHAIN),
    ("chain 8000", CHAIN),
];

/// `main` asks the wasm for the sample of a message *by its name*, so a message
/// with the same name as one before it shows that one's sample. It is the sample
/// of the message picked here.
const SAME_NAME: &str =
    "main shows the sample of the first message of that name, not the one picked";

/// `a.localeCompare(b)` of ICU, for names made of letters, digits and `_`:
/// `_` before digits before letters, letters by their letter and then lowercase
/// before uppercase, and a name before a longer one that starts with it.
fn locale_order(a: &str, b: &str) -> Ordering {
    let primary = |c: char| match c {
        '_' => (0, c),
        '0'..='9' => (1, c),
        _ => (2, c.to_ascii_lowercase()),
    };
    let by_letter = a.chars().map(primary).cmp(b.chars().map(primary));
    by_letter.then_with(|| {
        let lower_first = |c: char| c.is_ascii_uppercase();
        a.chars().map(lower_first).cmp(b.chars().map(lower_first))
    })
}

fn kind_name(kind: EntryKind) -> &'static str {
    match kind {
        EntryKind::Message => "message",
        EntryKind::Enum => "enum",
    }
}

fn entry_json(entry: &Entry) -> Value {
    serde_json::json!({
        "fullName": entry.full_name,
        "kind": kind_name(entry.kind),
        "name": entry.name,
    })
}

/// A long text as the corpus keeps it: its length and both ends.
fn digest(text: &str) -> Value {
    let chars: Vec<char> = text.chars().collect();
    let head: String = chars.iter().take(160).collect();
    let tail: String = chars[chars.len().saturating_sub(160)..].iter().collect();
    // `length` is in UTF-16 units, as JavaScript counts.
    serde_json::json!({ "head": head, "length": text.encode_utf16().count(), "tail": tail })
}

/// What the page shows of `entry`, as the corpus keeps it: `{ copy, display }`
/// (digested unless `full`), or `{ failed }` with the reason.
fn shown(schema: &logic_parsers::ProtobufSchemaInfo, entry: &Entry, full: bool) -> Value {
    match detail(schema, entry) {
        Some(Ok(shown)) if full => {
            serde_json::json!({ "copy": shown.copy, "display": shown.display })
        }
        Some(Ok(shown)) => {
            serde_json::json!({ "copy": digest(&shown.copy), "display": digest(&shown.display) })
        }
        Some(Err(error)) => serde_json::json!({ "failed": error }),
        None => serde_json::json!({ "failed": "no such entry" }),
    }
}

/// Why `case` differs from `main`, or `None` if it does not.
fn run(case: &Case) -> Option<String> {
    let source = case.source.clone().unwrap_or_else(|| {
        big::build(
            case.template.as_deref().unwrap_or_default(),
            case.n.unwrap_or_default(),
        )
    });
    let expected = &case.expected;
    let schema = match (read_schema(&source), expected["kind"].as_str()) {
        (Err(error), Some("error")) => {
            let same = expected["error"] == error.message.as_str()
                && expected["line"].as_u64() == error.line.map(u64::from);
            return (!same).then(|| format!("error {error:?}, main {}", expected["error"]));
        }
        (Ok(schema), Some("ok")) => schema,
        (Ok(_), _) => return Some("read, main refused it".into()),
        (Err(error), _) => return Some(format!("refused with {error:?}, main read it")),
    };
    let listed = entries(&schema, locale_order);
    let full = expected["entries"]["all"].is_array();
    let want = &expected["entries"];
    let have: Vec<Value> = listed.iter().map(entry_json).collect();
    let same_entries = if full {
        want["all"].as_array() == Some(&have)
    } else {
        let edge = |from: usize, to: usize| have[from.min(have.len())..to.min(have.len())].to_vec();
        want["count"] == have.len()
            && want["head"].as_array() == Some(&edge(0, 3))
            && want["tail"].as_array() == Some(&edge(have.len().saturating_sub(3), have.len()))
    };
    if !same_entries {
        return Some(format!("entries differ: {have:?}"));
    }
    let mut differing = BTreeMap::new();
    for (full_name, main) in expected["details"].as_object().into_iter().flatten() {
        let entry = listed.iter().find(|e| e.full_name == *full_name);
        let ours = entry.map(|entry| shown(&schema, entry, full));
        let same = match (&ours, main["failed"].as_str()) {
            (Some(ours), None) => ours == main,
            (Some(ours), Some(failed)) => ours["failed"].as_str().is_some_and(|ours| {
                // `Error: x` is how JavaScript writes a thrown string.
                failed == format!("Error: {ours}")
            }),
            (None, _) => false,
        };
        if !same {
            differing.insert(full_name.clone(), ours);
        }
    }
    (!differing.is_empty()).then(|| format!("{differing:?}"))
}

#[test]
fn matches_main() {
    let cases: Vec<Case> = serde_json::from_str(include_str!("javascript/corpus.json"))
        .unwrap_or_else(|error| unreachable!("{error}"));
    assert!(cases.len() > 300, "{} cases", cases.len());
    // Each case reads a schema and shows every entry it is held to, so it is a
    // thread of its own with a wasm module's stack.
    let reasons: BTreeMap<_, _> = DIFFERENCES.iter().copied().collect();
    let mut failures = Vec::new();
    let mut differing = Vec::new();
    for case in cases {
        let name = case.name.clone();
        let outcome = std::thread::Builder::new()
            .stack_size(1024 * 1024)
            .spawn(move || run(&case))
            .unwrap_or_else(|error| unreachable!("{error}"))
            .join()
            .unwrap_or_else(|_| Some("overflowed the stack or panicked".into()));
        match (outcome, reasons.contains_key(name.as_str())) {
            (Some(why), false) => failures.push(format!("{name}: {why}")),
            (None, true) => failures.push(format!("{name}: listed in DIFFERENCES but the same")),
            (Some(_), true) => differing.push(name),
            (None, false) => {}
        }
    }
    assert!(
        failures.is_empty(),
        "{} differ:\n{}",
        failures.len(),
        failures.join("\n")
    );
    assert_eq!(differing.len(), DIFFERENCES.len());
}
