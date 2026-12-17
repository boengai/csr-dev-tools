//! The column handle ids and the grid, against `main`.

use logic_diagram::{HandleKind, column_handle_id, grid_positions, parse_column_handle_id};
use serde::Deserialize;

use crate::corpus;

#[derive(Deserialize)]
pub(crate) struct Handle {
    #[serde(rename = "columnId")]
    column_id: String,
    #[serde(rename = "handle")]
    id: String,
    kind: String,
    table: String,
}

#[derive(Deserialize)]
pub(crate) struct Read {
    column: Option<String>,
    handle: String,
    kind: String,
    table: String,
}

fn kind(text: &str) -> HandleKind {
    if text == "source" {
        HandleKind::Source
    } else {
        HandleKind::Target
    }
}

#[test]
fn a_handle_id_is_made_and_read_as_main_makes_and_reads_it() {
    let corpus = corpus();
    assert!(corpus.handles.len() > 250 && corpus.reads.len() > 2000);
    for row in corpus.handles {
        assert_eq!(
            column_handle_id(&row.table, &row.column_id, kind(&row.kind)),
            row.id
        );
    }
    for row in corpus.reads {
        assert_eq!(
            parse_column_handle_id(&row.handle, &row.table, kind(&row.kind)),
            row.column,
            "{row:?}",
            row = (&row.handle, &row.table, &row.kind)
        );
    }
}

#[test]
fn the_grid_is_main_s_for_each_count() {
    for (count, main) in corpus().grid.iter().enumerate() {
        let ours: Vec<(f64, f64)> = grid_positions(count).iter().map(|p| (p.x, p.y)).collect();
        let main: Vec<(f64, f64)> = main
            .iter()
            .map(|p| (p["x"].as_f64().unwrap(), p["y"].as_f64().unwrap()))
            .collect();
        assert_eq!(ours, main, "{count} tables");
    }
}
