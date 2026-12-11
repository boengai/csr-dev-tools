//! The tables of the specs, as `main`'s `makeTable` and `makeColumn` make them.

use logic_diagram::{
    ColumnConstraint, ColumnType, Extra, Position, RelationKind, SchemaRelationship, SchemaTable,
    TableColumn,
};

pub(crate) fn table(name: &str, id: &str, columns: Vec<TableColumn>) -> SchemaTable {
    SchemaTable {
        columns,
        id: id.to_owned(),
        name: name.to_owned(),
        position: Position::default(),
        extra: Extra::new(),
    }
}

/// `makeColumn`: nullable, with `set` applied to the four flags.
pub(crate) fn column(
    name: &str,
    id: &str,
    column_type: ColumnType,
    set: impl FnOnce(&mut ColumnConstraint),
) -> TableColumn {
    let mut constraints = ColumnConstraint {
        is_nullable: true,
        ..ColumnConstraint::default()
    };
    set(&mut constraints);
    TableColumn {
        constraints,
        id: id.to_owned(),
        name: name.to_owned(),
        column_type,
        extra: Extra::new(),
    }
}

pub(crate) fn plain(_: &mut ColumnConstraint) {}

pub(crate) fn key(c: &mut ColumnConstraint) {
    c.is_primary_key = true;
    c.is_nullable = false;
    c.is_unique = true;
}

pub(crate) fn required(c: &mut ColumnConstraint) {
    c.is_nullable = false;
}

pub(crate) fn relation(
    id: &str,
    kind: RelationKind,
    source: (&str, &str),
    target: (&str, &str),
) -> SchemaRelationship {
    SchemaRelationship {
        id: id.to_owned(),
        relation_type: kind,
        source_column_id: source.1.to_owned(),
        source_table_id: source.0.to_owned(),
        target_column_id: target.1.to_owned(),
        target_table_id: target.0.to_owned(),
        extra: Extra::new(),
    }
}

pub(crate) fn users_and_posts() -> (Vec<SchemaTable>, Vec<SchemaRelationship>) {
    let users = table(
        "users",
        "t1",
        vec![column("id", "c1", ColumnType::Serial, key)],
    );
    let posts = table(
        "posts",
        "t2",
        vec![
            column("id", "c2", ColumnType::Serial, key),
            column("user_id", "c3", ColumnType::Int, |c| {
                c.is_foreign_key = true;
                c.is_nullable = false;
            }),
        ],
    );
    let link = relation("r1", RelationKind::OneToMany, ("t1", "c1"), ("t2", "c3"));
    (vec![users, posts], vec![link])
}
