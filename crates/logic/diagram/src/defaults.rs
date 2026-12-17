//! A new column (`src/diagram/defaults.ts`).

use crate::minters::IdMinters;
use crate::schema::{ColumnConstraint, ColumnType, TableColumn};

/// `createDefaultColumn`: a column with the next id, nullable unless it is the
/// primary key, which is an `INT` and unique.
pub fn default_column(
    name: &str,
    is_primary_key: bool,
    minters: &mut dyn IdMinters,
) -> TableColumn {
    TableColumn {
        constraints: ColumnConstraint {
            is_foreign_key: false,
            is_nullable: !is_primary_key,
            is_primary_key,
            is_unique: is_primary_key,
            extra: crate::schema::Extra::new(),
        },
        id: minters.column(),
        name: name.to_owned(),
        column_type: if is_primary_key {
            ColumnType::Int
        } else {
            ColumnType::Varchar
        },
        extra: crate::schema::Extra::new(),
    }
}
