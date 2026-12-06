use crate::document::DiagramDocument;
use crate::minters::IdMinters;
use crate::operations::relations::without_relations_where;
use crate::schema::{ColumnId, ColumnType, TableColumn};

/// `addColumn`: the column, given the next id whatever id it came with, at the
/// end of the table's columns. `None` for a table that is not in the document.
pub fn add_column(
    doc: &DiagramDocument,
    table_id: &str,
    column: TableColumn,
    minters: &mut dyn IdMinters,
) -> Option<(DiagramDocument, ColumnId)> {
    let mut next = doc.clone();
    let table = next.tables.get_mut(table_id)?;
    let id = minters.column();
    table.columns.push(TableColumn {
        id: id.clone(),
        ..column
    });
    Some((next, id))
}

/// The constraints to change; a flag left out stays as it is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ConstraintPatch {
    pub is_foreign_key: Option<bool>,
    pub is_nullable: Option<bool>,
    pub is_primary_key: Option<bool>,
    pub is_unique: Option<bool>,
}

/// The parts of a column to change (`Partial<TableColumn>`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ColumnPatch {
    pub id: Option<ColumnId>,
    pub name: Option<String>,
    pub column_type: Option<ColumnType>,
    pub constraints: Option<ConstraintPatch>,
}

/// `updateColumn`. `None` for a table or a column that is not there.
pub fn update_column(
    doc: &DiagramDocument,
    table_id: &str,
    column_id: &str,
    patch: ColumnPatch,
) -> Option<DiagramDocument> {
    let mut next = doc.clone();
    let columns = &mut next.tables.get_mut(table_id)?.columns;
    let column = columns.iter_mut().find(|c| c.id == column_id)?;
    if let Some(id) = patch.id {
        column.id = id;
    }
    if let Some(name) = patch.name {
        column.name = name;
    }
    if let Some(column_type) = patch.column_type {
        column.column_type = column_type;
    }
    if let Some(flags) = patch.constraints {
        let constraints = &mut column.constraints;
        constraints.is_foreign_key = flags.is_foreign_key.unwrap_or(constraints.is_foreign_key);
        constraints.is_nullable = flags.is_nullable.unwrap_or(constraints.is_nullable);
        constraints.is_primary_key = flags.is_primary_key.unwrap_or(constraints.is_primary_key);
        constraints.is_unique = flags.is_unique.unwrap_or(constraints.is_unique);
    }
    Some(next)
}

/// `deleteColumn`: the column, and the relations that start or end in it.
/// `None` for a table or a column that is not there.
pub fn delete_column(
    doc: &DiagramDocument,
    table_id: &str,
    column_id: &str,
) -> Option<DiagramDocument> {
    if !doc
        .tables
        .get(table_id)?
        .columns
        .iter()
        .any(|c| c.id == column_id)
    {
        return None;
    }
    let ends_here = |table: &str, column: &str| table == table_id && column == column_id;
    let mut next = without_relations_where(doc, |relation| {
        ends_here(&relation.source.table_id, &relation.source.column_id)
            || ends_here(&relation.target.table_id, &relation.target.column_id)
    });
    next.tables
        .get_mut(table_id)?
        .columns
        .retain(|c| c.id != column_id);
    Some(next)
}
