//! The differential test: `parse_schema` against what `main`'s
//! `parseGraphqlSchema` (`src/utils/graphql-schema-viewer.ts`, on `graphql` 17)
//! answered in Node over `javascript/corpus.json`. `javascript/corpus.mjs`
//! writes the corpus, from the schemas in `javascript/cases.mjs`, mutations of
//! them, and generated schemas too big to keep, which `big` builds again from
//! the templates the corpus names.
//!
//! A case passes when both accept the schema and show the same types, or both
//! refuse it the same way: a syntax error on the same line, or the rules'
//! fixed message. The cases where the two part are in `DIFFERENCES`, each with
//! what differs and why, and the test fails if the list is not exactly the
//! cases that differ, so a difference cannot be added or fixed unseen.

#![cfg(test)]

use std::collections::HashMap;

use logic_graphql_schema::{ParseError, SchemaInfo, TypeInfo, parse_schema};
use serde::Deserialize;
use serde_json::{Value, json};

#[path = "javascript/big.rs"]
mod big;

#[derive(Deserialize)]
struct Case {
    name: String,
    sdl: Option<String>,
    template: Option<String>,
    n: Option<usize>,
    expected: Expected,
}

#[derive(Deserialize)]
struct Expected {
    ok: bool,
    kind: Option<String>,
    line: Option<usize>,
    view: Option<Value>,
    summary: Option<Value>,
}

/// `graphql-js` 17 reads syntax that `apollo-parser` 0.8 does not: a description
/// before an operation, a fragment and a variable definition, and directives on
/// a directive definition with `extend directive` (the spec draft's
/// "schema coordinates" work). A schema that has one is refused here with a
/// syntax error, where `main` shows it, or says only "Failed to parse GraphQL
/// schema". None is SDL a schema would hold: the operations and fragments are
/// left out of what the viewer shows.
const NEWER_SYNTAX: &str = "graphql 17's syntax that apollo-parser 0.8 does not read";

/// `apollo-parser` takes a comma after `extend`, or between a description and
/// its definition, for a token, where `graphql-js` skips it like any other.
const COMMA: &str = "a comma right after `extend` or a description";

/// `apollo-parser` stops at 500 levels of nesting (lists, selections, object
/// values, fragments), to keep its stack. `graphql-js` goes on until its own
/// stack ends, around a thousand levels or a few thousand, by the construct.
const DEPTH: &str = "nesting past apollo-parser's limit of 500 levels";

/// The cases where `apollo-compiler` and `graphql-js` answer differently, and
/// the reason. Each is a place `apollo-parser` reads the SDL its own way.
const DIFFERENCES: &[(&str, &str)] = &[
    ("directive on directive def v17", NEWER_SYNTAX),
    ("extend directive v17", NEWER_SYNTAX),
    ("query description", NEWER_SYNTAX),
    ("extend comma", COMMA),
    ("description comma", COMMA),
    ("description before fragment", NEWER_SYNTAX),
    ("description before variable", NEWER_SYNTAX),
    ("deepFragments 520", DEPTH),
    ("deepList 520", DEPTH),
    ("deepObject 520", DEPTH),
    ("deepSelection 520", DEPTH),
    ("deepType 520", DEPTH),
    ("deepFragments 1000", DEPTH),
    ("deepList 1000", DEPTH),
    ("deepObject 1000", DEPTH),
    ("deepSelection 1000", DEPTH),
    ("deepType 1000", DEPTH),
    ("deepFragments 5000", DEPTH),
    ("deepList 5000", DEPTH),
    ("deepObject 5000", DEPTH),
    ("deepSelection 5000", DEPTH),
    ("deepType 5000", DEPTH),
];

fn corpus() -> Vec<Case> {
    let corpus: Vec<Case> = serde_json::from_str(include_str!("javascript/corpus.json")).unwrap();
    assert!(corpus.len() > 1500, "the corpus is not empty");
    corpus
}

fn kind(kind: &str, line: Option<usize>) -> String {
    match line {
        Some(line) => format!("{kind} at line {line}"),
        None => kind.to_owned(),
    }
}

/// What the port refused the schema with, as the corpus says it.
fn refusal(error: &ParseError) -> String {
    match error {
        ParseError::Empty => kind("empty", None),
        ParseError::Located { line, .. } => kind("located", Some(*line)),
        ParseError::Invalid => kind("invalid", None),
    }
}

fn fields(fields: Option<&Vec<logic_graphql_schema::FieldInfo>>) -> Value {
    let Some(fields) = fields else {
        return Value::Null;
    };
    fields
        .iter()
        .map(|field| {
            json!({
                "args": field.args.iter().map(|arg| json!({
                    "defaultValue": arg.default_value,
                    "description": arg.description,
                    "formattedType": arg.formatted_type,
                    "isList": arg.is_list,
                    "isNonNull": arg.is_non_null,
                    "name": arg.name,
                    "typeName": arg.type_name,
                })).collect::<Vec<_>>(),
                "deprecationReason": field.deprecation_reason,
                "description": field.description,
                "formattedType": field.formatted_type,
                "isList": field.is_list,
                "isNonNull": field.is_non_null,
                "name": field.name,
                "typeKind": format!("{:?}", field.type_kind),
                "typeName": field.type_name,
            })
        })
        .collect()
}

fn type_view(info: &TypeInfo) -> Value {
    let values = info.enum_values.as_ref().map(|values| {
        values
            .iter()
            .map(|value| {
                json!({
                    "deprecationReason": value.deprecation_reason,
                    "description": value.description,
                    "name": value.name,
                })
            })
            .collect::<Vec<_>>()
    });
    json!({
        "description": info.description,
        "enumValues": values,
        "fields": fields(info.fields.as_ref()),
        "inputFields": fields(info.input_fields.as_ref()),
        "interfaces": info.interfaces,
        "kind": format!("{:?}", info.kind),
        "name": info.name,
        "possibleTypes": info.possible_types,
    })
}

fn view(schema: &SchemaInfo) -> Value {
    json!({
        "mutationTypeName": schema.mutation_type_name,
        "queryTypeName": schema.query_type_name,
        "subscriptionTypeName": schema.subscription_type_name,
        "types": schema.types.iter().map(type_view).collect::<Vec<_>>(),
    })
}

/// `summary` of `corpus.mjs`.
fn summary(schema: &SchemaInfo) -> Value {
    let count = |pick: &dyn Fn(&TypeInfo) -> usize| schema.types.iter().map(pick).sum::<usize>();
    let all_fields = || {
        schema
            .types
            .iter()
            .flat_map(|info| info.fields.iter().chain(&info.input_fields).flatten())
    };
    let defaults: String = all_fields()
        .flat_map(|field| &field.args)
        .map(|arg| arg.default_value.clone().unwrap_or_default())
        .collect();
    let characters: Vec<char> = defaults.chars().collect();
    let head: String = characters.iter().take(120).collect();
    let tail: String = characters[characters.len().saturating_sub(120)..]
        .iter()
        .collect();
    json!({
        "args": all_fields().map(|field| field.args.len()).sum::<usize>(),
        "defaultsHead": head,
        "defaultsLength": defaults.encode_utf16().count(),
        "defaultsTail": tail,
        "enumValues": count(&|info| info.enum_values.as_ref().map_or(0, Vec::len)),
        "fields": count(&|info| info.fields.as_ref().map_or(0, Vec::len)),
        "first": schema.types.first().map(|info| &info.name),
        "inputFields": count(&|info| info.input_fields.as_ref().map_or(0, Vec::len)),
        "interfaces": count(&|info| info.interfaces.as_ref().map_or(0, Vec::len)),
        "mutationTypeName": schema.mutation_type_name,
        "names": schema.types.iter().map(|info| &info.name).collect::<Vec<_>>(),
        "possibleTypes": count(&|info| info.possible_types.as_ref().map_or(0, Vec::len)),
        "queryTypeName": schema.query_type_name,
        "subscriptionTypeName": schema.subscription_type_name,
    })
}

/// How `main` ordered the names, for the sort the browser does: the position
/// each had in the answer.
fn collation(expected: &Expected) -> HashMap<String, usize> {
    let names: Vec<String> = match (&expected.view, &expected.summary) {
        (Some(view), _) => view["types"]
            .as_array()
            .unwrap()
            .iter()
            .map(|info| info["name"].as_str().unwrap().to_owned())
            .collect(),
        (_, Some(summary)) => serde_json::from_value(summary["names"].clone()).unwrap(),
        _ => Vec::new(),
    };
    names
        .into_iter()
        .enumerate()
        .map(|(at, name)| (name, at))
        .collect()
}

/// What differs about a case, if anything.
fn difference(case: &Case, sdl: &str) -> Option<String> {
    let ranks = collation(&case.expected);
    let rank = |name: &str| ranks.get(name).copied().unwrap_or(usize::MAX);
    let answer = parse_schema(sdl, |a, b| rank(a).cmp(&rank(b)));
    let expected = &case.expected;
    match (answer, expected.ok) {
        (Ok(schema), true) => {
            let (got, want) = match (&expected.view, &expected.summary) {
                (Some(want), _) => (view(&schema), want.clone()),
                (_, Some(want)) => (summary(&schema), want.clone()),
                _ => return Some("the corpus has no answer".to_owned()),
            };
            (got != want).then(|| format!("shows {got}\n  expected {want}"))
        }
        (Err(error), false) => {
            let want = kind(expected.kind.as_deref().unwrap_or("no kind"), expected.line);
            let got = refusal(&error);
            (got != want).then(|| format!("refused as {got}, `main` as {want}"))
        }
        (Ok(_), false) => Some(format!(
            "accepts it, `main` refuses it as {}",
            kind(expected.kind.as_deref().unwrap_or("no kind"), expected.line)
        )),
        (Err(error), true) => Some(format!(
            "refuses it as {}, `main` shows it",
            refusal(&error)
        )),
    }
}

#[test]
fn the_port_answers_as_main_does_except_where_it_says_it_does_not() {
    let mut differences = Vec::new();
    for case in corpus() {
        let sdl = match (&case.sdl, &case.template, case.n) {
            (Some(sdl), ..) => sdl.clone(),
            (_, Some(template), Some(n)) => big::build(template, n),
            _ => panic!("{} has no schema", case.name),
        };
        if let Some(what) = difference(&case, &sdl) {
            differences.push((case.name.clone(), what));
        }
    }
    let report: Vec<String> = differences
        .iter()
        .map(|(name, what)| format!("{name}: {}", what.chars().take(300).collect::<String>()))
        .collect();
    let names: Vec<&str> = differences.iter().map(|(name, _)| name.as_str()).collect();
    let documented: Vec<&str> = DIFFERENCES.iter().map(|(name, _)| *name).collect();
    assert_eq!(names, documented, "differences:\n{}", report.join("\n"));
}
