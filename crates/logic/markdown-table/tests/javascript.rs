//! The differential test: the table and the editor's edits against what
//! `main`'s `generateMarkdownTable` and `MarkdownTableGenerator.tsx` answered
//! in Node, over `javascript/corpus.json`. `javascript/corpus.mjs` writes it
//! from `main`'s own functions.

use logic_markdown_table::{Table, generate};
use serde::Deserialize;
use serde_json::Value;

#[derive(Deserialize)]
struct Corpus {
    tables: Vec<Built>,
    edits: Vec<Edited>,
    validity: Vec<Validity>,
}

#[derive(Deserialize)]
struct Built {
    alignments: Vec<logic_markdown_table::Align>,
    data: Vec<Vec<String>>,
    markdown: String,
}

#[derive(Deserialize)]
struct Edited {
    action: Action,
    result: Table,
    start: Table,
}

/// What `main`'s reducer was given: the box's text for a count.
#[derive(Deserialize)]
struct Action {
    #[serde(rename = "type")]
    kind: String,
    text: Option<String>,
    index: Option<usize>,
    r: Option<usize>,
    c: Option<usize>,
    val: Option<String>,
}

#[derive(Deserialize)]
struct Validity {
    valid: bool,
    value: String,
}

#[test]
fn every_table_is_main_s_to_the_letter() {
    let corpus: Corpus = serde_json::from_str(include_str!("javascript/corpus.json")).unwrap();
    assert!(corpus.tables.len() > 1000, "the corpus lost its tables");
    for built in corpus.tables {
        assert_eq!(
            generate(&built.data, &built.alignments),
            built.markdown,
            "{:?} {:?}",
            built.data,
            built.alignments
        );
    }
}

#[test]
fn every_edit_is_the_reducer_s() {
    let corpus: Corpus = serde_json::from_str(include_str!("javascript/corpus.json")).unwrap();
    assert!(corpus.edits.len() > 200, "the corpus lost its edits");
    for edited in corpus.edits {
        let Action {
            kind,
            text,
            index,
            r,
            c,
            val,
        } = edited.action;
        let mut table = edited.start.clone();
        match kind.as_str() {
            "CHANGE_ROWS" => table.change_rows(&text.clone().unwrap()),
            "CHANGE_COLS" => table.change_cols(&text.clone().unwrap()),
            "TOGGLE_ALIGN" => table.toggle_align(index.unwrap()),
            "UPDATE_CELL" => table.set_cell(r.unwrap(), c.unwrap(), val.clone().unwrap()),
            other => panic!("an action the corpus has and the test does not: {other}"),
        }
        assert_eq!(
            table, edited.result,
            "{kind} {text:?} {index:?} {r:?} {c:?} {val:?} on {:?}",
            edited.start
        );
    }
}

/// `main` says a saved state is a grid when its rows, columns, cells and
/// alignments agree. The port also asks for a size the editor offers, which
/// every state of the corpus that `main` accepts has. A state it cannot read as
/// a table at all is not a grid either.
#[test]
fn a_saved_state_is_a_grid_when_main_says_it_is() {
    let corpus: Corpus = serde_json::from_str(include_str!("javascript/corpus.json")).unwrap();
    assert!(corpus.validity.iter().any(|case| case.valid));
    for case in corpus.validity {
        let value: Value = serde_json::from_str(&case.value).unwrap();
        let is_grid = serde_json::from_value::<Table>(value).is_ok_and(|table| table.is_grid());
        assert_eq!(is_grid, case.valid, "{}", case.value);
    }
}
