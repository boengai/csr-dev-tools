//! Where this Tool answers differently from `main` on purpose (#747), over the
//! cases of `tests/javascript/corpus.json`: `tests/javascript/differences.json`
//! lists each one with the answer this Tool gives and the reason, and
//! `every_difference_comes_out_as_stated` fails unless that list is exactly the
//! cases that differ, so a difference cannot be added or fixed unseen. A case
//! that is not listed matches `main`.
//!
//! The list is written by `write_the_differences` (`cargo test -p
//! tool-env-file-converter write_the_differences -- --ignored`), which gives
//! each case its reason from what `main`'s reader and this Tool's read of the
//! source, or the keys of what is written, do not share.

use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use super::javascript::{Case, corpus, mode};

pub(super) const MULTI_LINE: &str = "a quoted value that spans lines is one value, as in dotenv (main reads a line at a time and cuts it)";
pub(super) const ESCAPES: &str = "a double-quoted value unescapes \\n, \\r, \\\\ and \\\" (main keeps the backslashes, so a round trip adds more)";
pub(super) const QUOTED_KEY: &str =
    "a key in quotes ends at its closing quote, so it may hold = (main splits at the first =)";
pub(super) const YAML_QUOTING: &str = ".env -> YAML quotes each scalar that YAML reads as another type or as markup, and escapes a line break or control character (main writes [1,2], yes, 0x1F, a lone CR bare)";
pub(super) const WRITER_KEY: &str = "JSON/YAML -> .env quotes a key that would not read back as itself: one with =, a line break, space at an end, or a leading # or quote";
pub(super) const WRITER_ESCAPES: &str = "JSON/YAML -> .env writes a line feed and a carriage return as \\n and \\r, so an entry is one line, and the reader reads them back";

/// What this Tool answers where `main` answers otherwise, and why.
#[derive(Deserialize, Serialize)]
pub(super) struct Difference {
    mode: String,
    input: String,
    reason: String,
    ok: bool,
    text: String,
    notice: Option<String>,
}

fn listed() -> &'static [Difference] {
    static LIST: OnceLock<Vec<Difference>> = OnceLock::new();
    LIST.get_or_init(|| {
        let list: Vec<Difference> =
            serde_json::from_str(include_str!("../../tests/javascript/differences.json")).unwrap();
        assert!(list.len() > 100, "the list of differences lost its cases");
        list
    })
}

/// Whether the Tool answers `case` as `main` did.
fn same_as_main(case: &Case) -> bool {
    let answer = (mode(&case.mode).convert)(&case.input);
    let (ok, text) = (case.ok.unwrap(), case.text.as_deref().unwrap());
    match (ok, answer) {
        (true, Ok(noted)) => noted.text == text && noted.notices.first() == case.notice.as_ref(),
        (false, Err(message)) if text.starts_with("Unexpected ") => !message.is_empty(),
        (false, Err(message)) => message == text,
        _ => false,
    }
}

/// What the Tool answers: whether it converted, the text, the notice.
fn ours(case: &Case) -> (bool, String, Option<String>) {
    match (mode(&case.mode).convert)(&case.input) {
        Ok(noted) => (true, noted.text, noted.notices.into_iter().next()),
        Err(message) => (false, message, None),
    }
}

/// Whether `main` answered a case as this Tool is listed to answer it.
pub(super) fn is_listed(case: &Case) -> bool {
    listed()
        .iter()
        .any(|difference| difference.mode == case.mode && difference.input == case.input)
}

#[test]
fn every_difference_comes_out_as_stated() {
    let cases = corpus();
    for difference in listed() {
        let case = cases
            .iter()
            .find(|case| case.mode == difference.mode && case.input == difference.input)
            .unwrap_or_else(|| panic!("not in the corpus: {:?}", difference.input));
        let context = format!("{} of {:?}", difference.mode, difference.input);
        assert!(
            !same_as_main(case),
            "listed but the same as main: {context}"
        );
        assert_eq!(
            ours(case),
            (
                difference.ok,
                difference.text.clone(),
                difference.notice.clone()
            ),
            "{context}"
        );
        assert_eq!(reason(case), Some(difference.reason.as_str()), "{context}");
    }
    let unlisted: Vec<_> = cases
        .iter()
        .filter(|case| !case.blank && !super::javascript::differs_on_purpose(case))
        .filter(|case| !same_as_main(case) && !is_listed(case))
        .map(|case| format!("{} of {:?}", case.mode, case.input))
        .collect();
    assert_eq!(unlisted, Vec::<String>::new(), "differs and is not listed");
}

/// The corpus holds no line that starts with a quote and has an `=` after the
/// closing one, so `QUOTED_KEY` is held by `logic-env`'s tests and `modes.rs`.
#[test]
fn the_list_holds_every_kind_of_difference() {
    let listed = listed();
    // `.env` -> YAML writes what `main` writes (#1074), so `YAML_QUOTING` has no
    // case left: it stays for `reason`, which a new difference would need.
    for reason in [MULTI_LINE, ESCAPES, WRITER_KEY, WRITER_ESCAPES] {
        assert!(
            listed.iter().any(|difference| difference.reason == reason),
            "{reason}"
        );
    }
}

/// `main`'s reader: a line at a time, the text before the first `=` and after it.
fn main_entries(input: &str) -> Vec<(String, String)> {
    let mut entries = Vec::new();
    for line in input.split('\n') {
        let line = ui::text::trim_js(line);
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let (key, value) = (ui::text::trim_js(key), ui::text::trim_js(value));
        let quoted = ['"', '\'']
            .iter()
            .any(|quote| value.starts_with(*quote) && value.ends_with(*quote));
        let value = if quoted {
            value.get(1..value.len() - 1).unwrap_or_default()
        } else {
            value
        };
        if !key.is_empty() {
            entries.push((key.to_owned(), value.to_owned()));
        }
    }
    entries
}

/// Why this Tool answers `case` otherwise than `main`, from what the two read
/// of a `.env` source, or the keys it writes.
fn reason(case: &Case) -> Option<&'static str> {
    if case.mode.ends_with("-to-env") {
        let written = ours(case).1;
        let keys = logic_env::parse_env(&written).ok()?.entries;
        let odd = |key: &str| {
            key.contains(['=', '\n', '\r'])
                || key.starts_with(['#', '"', '\''])
                || ui::text::trim_js(key) != key
        };
        return Some(if keys.iter().any(|(key, _)| odd(key)) {
            WRITER_KEY
        } else {
            WRITER_ESCAPES
        });
    }
    let new = logic_env::parse_env(&case.input).ok()?.entries;
    let old = main_entries(&case.input);
    if new == old {
        return (case.mode == "env-to-yaml").then_some(YAML_QUOTING);
    }
    let old_keys: Vec<_> = old.iter().map(|(key, _)| key).collect();
    if new.iter().any(|(key, _)| !old_keys.contains(&key)) {
        return Some(QUOTED_KEY);
    }
    let spans = |value: &str| {
        value.contains('\n')
            && (case.input.contains(value) || case.input.contains(&value.replace('\n', "\r\n")))
    };
    if new.iter().any(|(_, value)| spans(value)) {
        return Some(MULTI_LINE);
    }
    case.input.contains('\\').then_some(ESCAPES)
}

/// Writes `differences.json` from the corpus, or fails on a case with no reason.
#[test]
#[ignore = "writes tests/javascript/differences.json"]
fn write_the_differences() {
    let mut list = Vec::new();
    for case in corpus().into_iter().filter(|case| !case.blank) {
        if super::javascript::differs_on_purpose(&case) || same_as_main(&case) {
            continue;
        }
        let (ok, text, notice) = ours(&case);
        let reason = reason(&case).unwrap_or_else(|| panic!("no reason: {:?}", case.input));
        list.push(Difference {
            mode: case.mode,
            input: case.input,
            reason: reason.to_owned(),
            ok,
            text,
            notice,
        });
    }
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/javascript/differences.json"
    );
    std::fs::write(path, serde_json::to_string_pretty(&list).unwrap() + "\n").unwrap();
}
