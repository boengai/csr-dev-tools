use crate::defaults::default_column;
use crate::document::{DiagramDocument, EditorTable};
use crate::minters::IdMinters;
use crate::operations::relations::without_relations_where;
use crate::schema::{Extra, Position, TableId};

/// A table to add. Without a position it goes on the next place of the grid.
#[derive(Clone, Debug, PartialEq)]
pub struct NewTable {
    pub name: String,
    pub position: Option<Position>,
}

const GRID_X: f64 = 300.0;
const GRID_Y: f64 = 250.0;
const GRID_COLUMNS: usize = 4;

/// Where the table after `existing` others goes: four to a row.
fn default_position(existing: usize) -> Position {
    let place = |index: usize| f64::from(u32::try_from(index).unwrap_or(u32::MAX));
    Position {
        x: place(existing % GRID_COLUMNS) * GRID_X + 40.0,
        y: place(existing / GRID_COLUMNS) * GRID_Y + 40.0,
    }
}

/// `addTable`: a table with one primary key column, `id`, at the end of the
/// order.
pub fn add_table(
    doc: &DiagramDocument,
    input: NewTable,
    minters: &mut dyn IdMinters,
) -> (DiagramDocument, TableId) {
    let id = minters.table();
    let table = EditorTable {
        id: id.clone(),
        name: input.name,
        columns: vec![default_column("id", true, minters)],
        position: input
            .position
            .unwrap_or_else(|| default_position(doc.table_order.len())),
        extra: Extra::new(),
    };
    let mut next = doc.clone();
    next.tables.insert(id.clone(), table);
    next.table_order.push(id.clone());
    (next, id)
}

/// `renameTable`. `None` for an id that is not a table.
pub fn rename_table(doc: &DiagramDocument, id: &str, name: &str) -> Option<DiagramDocument> {
    let mut next = doc.clone();
    name.clone_into(&mut next.tables.get_mut(id)?.name);
    Some(next)
}

/// `moveTable`. `None` for an id that is not a table.
pub fn move_table(doc: &DiagramDocument, id: &str, position: Position) -> Option<DiagramDocument> {
    let mut next = doc.clone();
    next.tables.get_mut(id)?.position = position;
    Some(next)
}

/// `deleteTable`: the table, its place in the order and the relations that
/// start or end in it. `None` for an id that is not a table.
pub fn delete_table(doc: &DiagramDocument, id: &str) -> Option<DiagramDocument> {
    let mut next = without_relations_where(doc, |relation| {
        relation.source.table_id == id || relation.target.table_id == id
    });
    next.tables.remove(id)?;
    next.table_order.retain(|table| table != id);
    Some(next)
}
