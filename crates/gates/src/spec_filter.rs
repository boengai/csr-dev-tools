//! The Dioxus spec filter (`docs/quality/gates.md` → "The Dioxus spec
//! filter"). `scripts/spec-filter.mjs` prints it: its rows as Node evaluates
//! them, so no hand-written parser has to guess what an expression means, and
//! its entries as Vite's parser reads the source, because evaluating an object
//! loses a key written twice and says nothing of lines.

use std::collections::BTreeSet;

use serde_json::Value;

use crate::Finding;
use crate::paths::DIOXUS_SPEC_FILTER;

const RULE: &str = "spec-filter";

#[derive(Clone, Debug)]
pub struct SpecFilter {
    /// `JOURNEYS` as Node evaluates it, in its own key order.
    pub rows: Vec<Row>,
    /// What the `JOURNEYS` object literal holds, in source order.
    pub entries: Vec<Entry>,
    /// The line of each piece of code in the file that is neither an
    /// `import type` nor the `JOURNEYS` declaration.
    pub outside: Vec<usize>,
}

#[derive(Clone, Debug)]
pub struct Row {
    pub tool: String,
    pub test_match: Vec<String>,
    /// `None` when the row's `grep` is not a `RegExp`.
    pub grep: Option<Grep>,
}

#[derive(Clone, Debug)]
pub struct Grep {
    pub source: String,
    pub flags: String,
}

#[derive(Clone, Debug)]
pub struct Entry {
    /// `None` for what is not a `'<key>': …` property: a spread, say.
    pub tool: Option<String>,
    pub line: usize,
    /// Whether its line holds this entry, whole, and no other code.
    pub alone: bool,
    /// Whether its row is `{ grep, testMatch }` holding literals alone.
    pub written_out: bool,
}

/// Reads the filter as `scripts/spec-filter.mjs` prints it.
pub fn parse_spec_filter(json: &str) -> Result<SpecFilter, String> {
    let value: Value =
        serde_json::from_str(json).map_err(|error| format!("is not JSON: {error}"))?;
    Ok(SpecFilter {
        rows: list(&value, "rows")?
            .iter()
            .map(row)
            .collect::<Result<_, _>>()?,
        entries: list(&value, "entries")?
            .iter()
            .map(entry)
            .collect::<Result<_, _>>()?,
        outside: list(&value, "outside")?
            .iter()
            .map(line_number)
            .collect::<Result<_, _>>()?,
    })
}

fn line_number(value: &Value) -> Result<usize, String> {
    value
        .as_u64()
        .and_then(|line| usize::try_from(line).ok())
        .ok_or_else(|| format!("{value} is not a line number"))
}

fn list<'a>(value: &'a Value, name: &str) -> Result<&'a Vec<Value>, String> {
    value[name]
        .as_array()
        .ok_or_else(|| format!("`{name}` is not an array"))
}

fn string(value: &Value, what: &str) -> Result<String, String> {
    value
        .as_str()
        .map(str::to_owned)
        .ok_or_else(|| format!("{what} is {value}, not a string"))
}

fn row(value: &Value) -> Result<Row, String> {
    let grep = match &value["grep"] {
        Value::Null => None,
        grep => Some(Grep {
            source: string(&grep["source"], "a grep's source")?,
            flags: string(&grep["flags"], "a grep's flags")?,
        }),
    };
    Ok(Row {
        tool: string(&value["tool"], "a row's Tool")?,
        test_match: list(value, "testMatch")?
            .iter()
            .map(|file| string(file, "a testMatch entry"))
            .collect::<Result<_, _>>()?,
        grep,
    })
}

fn entry(value: &Value) -> Result<Entry, String> {
    let tool = match &value["tool"] {
        Value::Null => None,
        tool => Some(string(tool, "an entry's Tool")?),
    };
    let line = line_number(&value["line"])?;
    let flag = |name: &str| {
        value[name]
            .as_bool()
            .ok_or_else(|| format!("an entry has no `{name}`"))
    };
    Ok(Entry {
        tool,
        line,
        alone: flag("alone")?,
        written_out: flag("writtenOut")?,
    })
}

/// The filter has a line for exactly the ported Tools, so none skips parity;
/// the lines are sorted, one entry each (ADR-0038 §6), so a port adds one line.
pub fn check_spec_filter(
    ported: &BTreeSet<String>,
    filter: &SpecFilter,
    journey_files: &BTreeSet<String>,
) -> Vec<Finding> {
    let mut findings = check_tools(ported, filter);
    findings.extend(check_entries(&filter.entries));
    findings.extend(check_entries_are_the_rows(filter));
    findings.extend(check_nothing_else(&filter.outside));
    for row in &filter.rows {
        findings.extend(check_row(row, journey_files));
    }
    findings
}

fn check_tools(ported: &BTreeSet<String>, filter: &SpecFilter) -> Vec<Finding> {
    let tools: BTreeSet<String> = filter.rows.iter().map(|row| row.tool.clone()).collect();
    let missing = ported.difference(&tools).map(|key| {
        let message =
            "is ported but has no line in the Dioxus spec filter, so its parity checks never run";
        Finding::new(RULE, key, 0, message)
    });
    let extra = tools.difference(ported).map(|key| {
        let message = "has a line in the Dioxus spec filter but is not in the ported-Tool list";
        Finding::new(RULE, key, 0, message)
    });
    missing.chain(extra).collect()
}

fn check_entries(entries: &[Entry]) -> Vec<Finding> {
    let mut findings = Vec::new();
    let mut report = |line, message: String| {
        findings.push(Finding::new(RULE, DIOXUS_SPEC_FILTER, line, message));
    };
    let mut seen = BTreeSet::new();
    let mut last: Option<&str> = None;
    for entry in entries {
        let Some(tool) = entry.tool.as_deref() else {
            let message = "only a `'<tool>': { grep, testMatch }` entry may be in JOURNEYS";
            report(entry.line, message.to_owned());
            continue;
        };
        if !entry.alone {
            let message = format!("{tool}'s entry must be one line, holding nothing else");
            report(entry.line, message);
        }
        if !entry.written_out {
            let message = format!(
                "{tool}'s row must be written out, as `{{ grep, testMatch }}` holding literals: what is worked out could differ between this check and the run"
            );
            report(entry.line, message);
        }
        if !seen.insert(tool) {
            report(
                entry.line,
                format!("{tool} has two lines; the first is lost"),
            );
        } else if let Some(before) = last.filter(|before| *before > tool) {
            let message = format!("{tool} comes after {before}: keep the lines sorted by Tool");
            report(entry.line, message);
        }
        last = Some(tool);
    }
    findings
}

/// The file's only code is the object and the types it names. So what a line
/// says is what Playwright runs: nothing can replace or change its row later.
fn check_nothing_else(outside: &[usize]) -> Vec<Finding> {
    let message = "only `import type` lines and the `export const JOURNEYS` object may be in the filter: other code could change what a line says";
    outside
        .iter()
        .map(|line| Finding::new(RULE, DIOXUS_SPEC_FILTER, *line, message))
        .collect()
}

/// The object's entries are all that `JOURNEYS` holds, so the rules on the
/// lines hold for what Playwright runs.
fn check_entries_are_the_rows(filter: &SpecFilter) -> Vec<Finding> {
    let written: BTreeSet<&str> = filter
        .entries
        .iter()
        .filter_map(|entry| entry.tool.as_deref())
        .collect();
    let held: BTreeSet<&str> = filter.rows.iter().map(|row| row.tool.as_str()).collect();
    let added = held.difference(&written).map(|tool| {
        let message = "JOURNEYS holds it, but no line of the object does: write it as its own line";
        Finding::new(RULE, *tool, 0, message)
    });
    let removed = written.difference(&held).map(|tool| {
        let message = "has a line, but JOURNEYS does not hold it: something changes JOURNEYS after the object";
        Finding::new(RULE, *tool, 0, message)
    });
    added.chain(removed).collect()
}

/// Whether a pattern holds `\1` to `\9`, or `\k`. It reads escape by escape, so
/// that the `1` after an escaped backslash is only a `1`.
fn has_backreference(source: &str) -> bool {
    let mut chars = source.chars();
    while let Some(char) = chars.next() {
        if char == '\\' && matches!(chars.next(), Some('1'..='9' | 'k')) {
            return true;
        }
    }
    false
}

/// A row picks at least one journey file, and its grep means the same once
/// combined (`e2e/parity/dioxus-journeys.ts`): the source alone is kept, beside
/// the other lines' groups.
fn check_row(row: &Row, journey_files: &BTreeSet<String>) -> Vec<Finding> {
    let mut messages: Vec<String> = row
        .test_match
        .iter()
        .filter(|file| !journey_files.contains(*file))
        .map(|file| format!("{file} is not a spec file in e2e/ that `journeys` runs"))
        .collect();
    if row.test_match.is_empty() {
        messages.push("names no spec file in testMatch, so none of its journeys run".to_owned());
    }
    match &row.grep {
        None => messages.push("needs a RegExp as its grep, to pick its own journeys".to_owned()),
        Some(grep) if !grep.flags.is_empty() => messages.push(format!(
            "grep has the flags `{}`, which the combined filter drops: write the pattern without them",
            grep.flags
        )),
        Some(grep) if has_backreference(&grep.source) => messages.push(
            "grep has a backreference, which can point at another line's group once the lines are combined: write the pattern without one"
                .to_owned(),
        ),
        Some(_) => {}
    }
    messages
        .into_iter()
        .map(|message| Finding::new(RULE, &row.tool, 0, message))
        .collect()
}
