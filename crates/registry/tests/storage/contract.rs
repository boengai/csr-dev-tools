//! The comparison ADR-0032 Decision 8 and ADR-0035 §6 promise: the storage-key
//! table and the stored-value contract's key list (`e2e/stored-values/keys.json`)
//! name the same keys. A pure function over the table's keys and the list's text,
//! so a test can feed it a table or a list that is wrong.
//!
//! `registry` may depend on nothing (ADR-0035 §2), `serde_json` included, so the
//! list is read by a small reader that knows only the shapes `keys.json` uses.
//!
//! One normalisation, none needed beyond exact text: both files spell every key
//! out, so a key compares as its literal string. `keys.json` names the pattern a
//! Codec key comes from (`codec-mode`, `codec-source`, `handoff`) in each row's
//! `pattern` field, and the table's rows are literal too, so no pattern is ever
//! expanded. The `patterns` list (`csr-dev-tools-<modeStorageKey>-mode` and its
//! kin) is documentation with no `key` property, so it never counts as a key.

use std::collections::BTreeSet;

/// The one key `keys.json` lists that the table does not: the Mermaid handoff.
/// `persist::HandoffChannel` owns it, because a handoff is raw text read once and
/// deleted, not a saved input (`crates/persist/tests/handoff.rs` holds that
/// channel against the same list). `registry` cannot depend on `persist`, so the
/// key is named here once, and `compare` fails when the exception stops being one.
pub(crate) const HANDOFF_EXCEPTION: &str = "csr-dev-tools-handoff-mermaid-renderer";

enum Token {
    Str(String),
    Punct(char),
}

/// The strings and the structure of `text`. A bare scalar (a number, `true`,
/// `null`) is skipped: no key sits in one. An escape stays as written, since no
/// key spells one.
fn tokens(text: &str) -> Result<Vec<Token>, String> {
    let mut out = Vec::new();
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        match c {
            '"' => {
                let mut value = String::new();
                loop {
                    match chars.next() {
                        None => return Err("a string is never closed".to_owned()),
                        Some('"') => break,
                        Some('\\') => {
                            value.push('\\');
                            value.extend(chars.next());
                        }
                        Some(other) => value.push(other),
                    }
                }
                out.push(Token::Str(value));
            }
            '{' | '}' | '[' | ']' | ':' | ',' => out.push(Token::Punct(c)),
            _ => {}
        }
    }
    Ok(out)
}

fn is_str(token: Option<&Token>, text: &str) -> bool {
    matches!(token, Some(Token::Str(s)) if s == text)
}

fn is_punct(token: Option<&Token>, punct: &[char]) -> bool {
    matches!(token, Some(Token::Punct(p)) if punct.contains(p))
}

/// The `key` of every row of the top-level `keys` list, in file order. The Tools
/// under `neverSaved` have a `keys` list of their own, one level deeper, which is
/// not read.
fn listed_keys(json: &str) -> Result<Vec<String>, String> {
    let tokens = tokens(json)?;
    let at = |i: usize, back: usize| i.checked_sub(back).and_then(|j| tokens.get(j));
    let (mut depth, mut list_depth, mut found, mut row_has_key) = (0_usize, None, false, false);
    let mut keys = Vec::new();
    for (i, token) in tokens.iter().enumerate() {
        match token {
            Token::Punct('{') => {
                depth += 1;
                if depth == 3 {
                    row_has_key = false;
                }
            }
            Token::Punct('[') => {
                depth += 1;
                if depth == 2 && is_punct(at(i, 1), &[':']) && is_str(at(i, 2), "keys") {
                    // A reader that takes the last member (as the contract's
                    // own TypeScript does) would disagree with the first.
                    if found {
                        return Err("keys.json has two top-level `keys` lists".to_owned());
                    }
                    (list_depth, found) = (Some(depth), true);
                }
            }
            Token::Punct('}' | ']') => {
                if list_depth == Some(depth) {
                    list_depth = None;
                }
                depth = depth.saturating_sub(1);
            }
            Token::Str(name) if name == "key" && list_depth.is_some() && depth == 3 => {
                let is_property =
                    is_punct(at(i, 1), &['{', ',']) && is_punct(tokens.get(i + 1), &[':']);
                if let (true, Some(Token::Str(value))) = (is_property, tokens.get(i + 2)) {
                    if row_has_key {
                        return Err("a row of keys.json has two `key` properties".to_owned());
                    }
                    row_has_key = true;
                    keys.push(value.clone());
                }
            }
            _ => {}
        }
    }
    if found {
        Ok(keys)
    } else {
        Err("keys.json has no top-level `keys` list".to_owned())
    }
}

/// What differs between the table's keys and the key list's text. Empty when
/// they agree. Every message names the key and the file it is missing from.
pub(crate) fn compare(table: &[&str], json: &str) -> Vec<String> {
    let listed = match listed_keys(json) {
        Ok(keys) => keys,
        Err(why) => return vec![format!("keys.json cannot be read: {why}")],
    };
    let mut messages = Vec::new();
    let mut json_keys = BTreeSet::new();
    for key in &listed {
        if !json_keys.insert(key.as_str()) {
            messages.push(format!("{key} is listed twice in keys.json"));
        }
    }
    let table_keys: BTreeSet<&str> = table.iter().copied().collect();
    for key in table_keys.difference(&json_keys) {
        messages.push(format!(
            "{key} is in the storage-key table but not in keys.json"
        ));
    }
    for key in json_keys.difference(&table_keys) {
        if *key != HANDOFF_EXCEPTION {
            messages.push(format!(
                "{key} is in keys.json but not in the storage-key table"
            ));
        }
    }
    if table_keys.contains(HANDOFF_EXCEPTION) {
        messages.push(format!(
            "{HANDOFF_EXCEPTION} is in the storage-key table now: it is no longer an exception, so remove HANDOFF_EXCEPTION"
        ));
    }
    if !json_keys.contains(HANDOFF_EXCEPTION) {
        messages.push(format!(
            "{HANDOFF_EXCEPTION} is the handoff exception but keys.json does not list it"
        ));
    }
    messages
}
