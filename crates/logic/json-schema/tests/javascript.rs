//! The differential test: the validator against what `main`'s JSON Schema
//! Validator answered in Node (ajv 8.20.0), over `javascript/corpus.json`.
//! `javascript/corpus.mjs` writes the corpus, running `main`'s own
//! `validateJsonSchema` on the JSON-Schema-Test-Suite of the five drafts, on
//! schemas written for each keyword, on seeded random schemas with data on
//! their edges, and on malformed, deep and wide input.
//!
//! Each case is either as `main` answers it or one of the differences ADR-0033
//! allows (the engine is `jsonschema`, so the wording of a violation is its
//! own and the list of violations is not `ajv`'s). Each difference is named
//! below with its reason; a case that is neither fails.

use logic_json_schema::{Outcome, Violation, validate};
use serde::Deserialize;

#[derive(Deserialize)]
struct Place {
    keyword: String,
    path: String,
}

#[derive(Deserialize)]
struct Answer {
    kind: String,
    text: Option<String>,
    reason: Option<String>,
    violations: Option<Vec<Place>>,
}

#[derive(Deserialize)]
struct Case {
    label: String,
    draft: String,
    source: String,
    schema: String,
    /// What the suite says of the data, for the cases that come from it.
    expected: Option<bool>,
    main: Answer,
}

#[derive(Deserialize)]
struct Corpus {
    cases: Vec<Case>,
}

const CORPUS: &str = include_str!("javascript/corpus.json");

/// What the port answered, as `main`'s answer is named.
enum Port {
    Valid(String),
    Invalid(Vec<Violation>),
    Refused(String),
}

fn ask(case: &Case) -> Port {
    match validate(&case.source, &case.schema) {
        Ok(Outcome::Valid(text)) => Port::Valid(text),
        Ok(Outcome::Invalid(found, _)) => Port::Invalid(found),
        Err(message) => Port::Refused(message),
    }
}

fn kind(port: &Port) -> &'static str {
    match port {
        Port::Valid(_) => "valid",
        Port::Invalid(_) => "violations",
        Port::Refused(message) if message == "Invalid JSON in data input" => "data",
        Port::Refused(message) if message == "Invalid JSON in schema input" => "schema-text",
        Port::Refused(message) if message == "Invalid JSON Schema" => "schema",
        Port::Refused(_) => "bound",
    }
}

/// The difference between `main` and the port that a case is, or `None` when
/// the port answers as `main` does.
fn difference(case: &Case, port: &Port) -> Result<Option<&'static str>, String> {
    let main = case.main.kind.as_str();
    let port_kind = kind(port);
    let schema = case.schema.as_str();
    match (main, port_kind) {
        ("valid", "valid") => {
            let written = match port {
                Port::Valid(text) => Some(text.as_str()),
                _ => None,
            };
            if case.main.text.as_deref() != written {
                return Err(format!(
                    "{}: the data is written back as JSON.stringify writes it",
                    case.label
                ));
            }
            Ok(None)
        }
        ("violations", "violations") => Ok(violations_differ(case, port)),
        (m, p) if m == p => Ok(None),
        // A document this build does not read, `main` reads: a number past a
        // double (`1e999` is Infinity there), a lone surrogate escape.
        ("valid" | "violations", "data") => Ok(Some("data the JSON reader refuses")),
        ("valid" | "violations", "bound") => Ok(Some("nesting past 127 levels")),
        // `ajv` has its own strict mode, which refuses what the port checks.
        ("schema", _) => match case.main.reason.as_deref() {
            Some("unknown-keyword") => Ok(Some("ajv strict: an unknown keyword")),
            Some("unknown-format") => Ok(Some("ajv strict: every format is unknown")),
            Some("unknown-draft") => Ok(Some("ajv knows only draft-07")),
            Some("strict") => Ok(Some("ajv strict: a keyword it ignores")),
            Some("ref-loop") => Ok(Some("ajv overflows its stack on a $ref loop")),
            Some("meta") if schema.contains("\"enum\"") => {
                Ok(Some("ajv: an enum it is stricter about"))
            }
            Some("other") => Ok(Some("ajv: $id inside an unknown keyword")),
            reason => Err(format!(
                "{}: ajv refuses the schema ({reason:?}) and the port does not",
                case.label
            )),
        },
        // `ajv` answers a JavaScript-only way, and the suite says which.
        ("valid" | "violations", "valid" | "violations")
            if case.expected == Some(port_kind == "valid") =>
        {
            Ok(Some("ajv departs from the suite"))
        }
        ("valid", "violations") if schema.contains("nullable") => {
            Ok(Some("OpenAPI's nullable, which only ajv reads"))
        }
        ("valid", "violations") if schema.contains("__proto__") => {
            Ok(Some("a JavaScript property name"))
        }
        ("violations", "valid") if schema.contains("multipleOf") => {
            Ok(Some("ajv's float remainder"))
        }
        _ => Err(format!("{}: main {main}, port {port_kind}", case.label)),
    }
}

/// `ajv`'s name for a keyword, as the port names it: a missing property that a
/// `dependencies` asks for is a `required` one there.
fn rename(keyword: &str) -> String {
    match keyword {
        "false schema" => "falseSchema",
        "dependencies" => "required",
        other => other,
    }
    .to_owned()
}

/// The violations `main` lists, against the port's, as places (a path and a
/// keyword). The port lists a violation `ajv` lists, and `ajv` also lists what
/// each failed branch of `contains`, `if` and `not` said.
fn violations_differ(case: &Case, port: &Port) -> Option<&'static str> {
    let Port::Invalid(found) = port else {
        return None;
    };
    let mut wanted: Vec<(String, String)> = case
        .main
        .violations
        .iter()
        .flatten()
        .map(|place| (place.path.clone(), rename(&place.keyword)))
        .collect();
    let mut got: Vec<(String, String)> = found
        .iter()
        .map(|violation| (violation.path.clone(), violation.keyword.clone()))
        .collect();
    // `ajv` lists `additionalProperties` once for each member it finds.
    wanted.sort();
    wanted.dedup();
    got.sort();
    got.dedup();
    if wanted == got {
        return None;
    }
    if case.schema.contains("__proto__") {
        return Some("a JavaScript property name");
    }
    let listed_less = got.iter().all(|place| wanted.contains(place));
    let schema = case.schema.as_str();
    let branches = ["\"contains\"", "\"if\"", "\"not\"", "\"propertyNames\""]
        .iter()
        .any(|word| schema.contains(word));
    let cut = wanted.len() > logic_json_schema::MAX_VIOLATIONS;
    assert!(
        listed_less && (branches || cut),
        "{}: {got:?} against main's {wanted:?}",
        case.label
    );
    Some("a list without ajv's branch violations")
}

#[test]
fn every_case_is_as_main_answers_it_or_a_named_difference() {
    let corpus: Corpus = serde_json::from_str(CORPUS).unwrap();
    assert!(corpus.cases.len() > 8_000, "the corpus lost its inputs");
    let mut agree = 0_usize;
    let mut differences = std::collections::BTreeMap::<&str, usize>::new();
    for case in &corpus.cases {
        match difference(case, &ask(case)).unwrap() {
            None => agree += 1,
            Some(name) => *differences.entry(name).or_default() += 1,
        }
    }
    assert!(agree > 4_000, "only {agree} cases agree");
    let total: usize = differences.values().sum();
    assert!(total < 5_900, "{differences:?}");
}

/// The suite's own verdict for each of its cases, in every draft: the port is
/// held to it where `main` cannot be (`ajv` refuses drafts 4, 6, 2019-09 and
/// 2020-12 outright). The cases it does not meet are the ones that need a
/// document the page will not fetch, and the keywords this build leaves as
/// notes, as `main` does.
const NOT_MET: [&str; 10] = [
    "/refRemote:",
    "/dynamicRef:",
    "/vocabulary:",
    "/optional/cross-draft:",
    "/optional/content:",
    "/optional/format-assertion:",
    "/optional/zeroTerminatedFloats:",
    "/optional/ecmascript-regex: \\a is not an ECMA 262 control escape",
    "/optional/refOfUnknownKeyword:",
    "/optional/unknownKeyword:",
];

#[test]
fn the_suite_is_met_in_every_draft_but_where_it_needs_a_remote_document() {
    let corpus: Corpus = serde_json::from_str(CORPUS).unwrap();
    let (mut met, mut left) = (0_usize, 0_usize);
    for case in corpus.cases.iter().filter(|case| case.expected.is_some()) {
        let verdict = match ask(case) {
            Port::Valid(_) => Some(true),
            Port::Invalid(_) => Some(false),
            Port::Refused(_) => None,
        };
        if verdict == case.expected {
            met += 1;
        } else if NOT_MET.iter().any(|prefix| case.label.contains(prefix)) {
            left += 1;
        } else {
            panic!(
                "{} ({}): the suite says {:?}",
                case.label, case.draft, case.expected
            );
        }
    }
    assert!(met > 4_500, "{met} met");
    assert!(left < 200, "{left} not met");
}

/// A `$ref` to a document other than this one is refused, never fetched: the
/// suite's remote cases are schemas that cannot be compiled.
#[test]
fn a_remote_ref_is_a_schema_that_cannot_be_compiled() {
    let corpus: Corpus = serde_json::from_str(CORPUS).unwrap();
    let remote: Vec<&Case> = corpus
        .cases
        .iter()
        .filter(|case| case.label.contains("/refRemote:") && case.schema.contains("localhost:1234"))
        .collect();
    assert!(remote.len() > 50, "{}", remote.len());
    for case in remote {
        assert!(
            matches!(ask(case), Port::Refused(message) if message == "Invalid JSON Schema"),
            "{}",
            case.label
        );
    }
}
