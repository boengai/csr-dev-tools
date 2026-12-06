//! `operations/columns.spec.ts`.

use logic_diagram::operations::columns::{
    ColumnPatch, ConstraintPatch, add_column, delete_column, update_column,
};
use logic_diagram::operations::relations::{NewRelation, add_relation};
use logic_diagram::operations::tables::add_table;
use logic_diagram::{
    ColumnType, DiagramDocument, IdMinters, RelationKind, SequentialMinters, default_column,
};

use crate::documents::{first_column, named, reference};

fn seeded() -> (DiagramDocument, String) {
    let (doc, id) = add_table(
        &DiagramDocument::default(),
        named("users"),
        &mut SequentialMinters::default(),
    );
    (doc, id)
}

/// Minters that are past the ids `seeded` made.
fn after_seeded() -> SequentialMinters {
    let mut minters = SequentialMinters::default();
    minters.table();
    minters.column();
    minters
}

fn email() -> logic_diagram::TableColumn {
    default_column("email", false, &mut SequentialMinters::default())
}

#[test]
fn a_column_is_appended_to_the_table() {
    let (doc, table) = seeded();
    let (next, id) = add_column(&doc, &table, email(), &mut SequentialMinters::default()).unwrap();
    let columns = &next.tables[&table].columns;
    assert!(columns.iter().any(|column| column.id == id));
    assert_eq!(columns.last().map(|c| c.name.as_str()), Some("email"));
}

#[test]
fn a_column_is_given_the_next_id_whatever_id_it_came_with() {
    let (doc, table) = seeded();
    let mut minters = SequentialMinters::default();
    let came_with = default_column("email", false, &mut minters);
    assert_eq!(came_with.id, "c_1");
    let (_, id) = add_column(&doc, &table, came_with, &mut minters).unwrap();
    assert_eq!(id, "c_2");
}

#[test]
fn adding_a_column_to_a_table_that_is_not_there_changes_nothing() {
    let (doc, _) = seeded();
    assert_eq!(
        add_column(&doc, "missing", email(), &mut SequentialMinters::default()),
        None
    );
}

#[test]
fn a_column_is_patched() {
    let (doc, table) = seeded();
    let column = first_column(&doc, &table);
    let patch = ColumnPatch {
        name: Some("renamed".into()),
        column_type: Some(ColumnType::Bigint),
        ..ColumnPatch::default()
    };
    let next = update_column(&doc, &table, &column, patch).unwrap();
    let updated = &next.tables[&table].columns[0];
    assert_eq!(updated.name, "renamed");
    assert_eq!(updated.column_type, ColumnType::Bigint);
    assert!(updated.constraints.is_primary_key);
}

#[test]
fn a_patch_of_the_constraints_changes_the_flags_it_names_and_no_other() {
    let (doc, table) = seeded();
    let column = first_column(&doc, &table);
    let patch = ColumnPatch {
        constraints: Some(ConstraintPatch {
            is_foreign_key: Some(true),
            is_unique: Some(false),
            ..ConstraintPatch::default()
        }),
        ..ColumnPatch::default()
    };
    let flags = update_column(&doc, &table, &column, patch).unwrap().tables[&table].columns[0]
        .constraints
        .clone();
    assert!(flags.is_foreign_key && !flags.is_unique);
    assert!(flags.is_primary_key && !flags.is_nullable);
}

#[test]
fn a_patch_can_change_the_id_of_a_column() {
    let (doc, table) = seeded();
    let column = first_column(&doc, &table);
    let patch = ColumnPatch {
        id: Some("c_new".into()),
        ..ColumnPatch::default()
    };
    let next = update_column(&doc, &table, &column, patch).unwrap();
    assert_eq!(next.tables[&table].columns[0].id, "c_new");
}

#[test]
fn updating_a_table_or_a_column_that_is_not_there_changes_nothing() {
    let (doc, table) = seeded();
    let patch = || ColumnPatch {
        name: Some("x".into()),
        ..ColumnPatch::default()
    };
    assert_eq!(update_column(&doc, "missing", "c", patch()), None);
    assert_eq!(update_column(&doc, &table, "missing", patch()), None);
}

#[test]
fn a_deleted_column_takes_the_relations_that_touch_it() {
    let mut minters = after_seeded();
    let (doc, a) = seeded();
    let (doc, source) = add_column(&doc, &a, email(), &mut minters).unwrap();
    let (doc, b) = add_table(&doc, named("posts"), &mut minters);
    let target = first_column(&doc, &b);
    let relation = NewRelation {
        from: reference(&a, &source),
        to: reference(&b, &target),
        kind: RelationKind::OneToMany,
    };
    let (doc, _) = add_relation(&doc, relation, &mut minters).unwrap();
    let next = delete_column(&doc, &a, &source).unwrap();
    assert!(
        next.tables[&a]
            .columns
            .iter()
            .all(|column| column.id != source)
    );
    assert_eq!(next.relations.len(), 0);
    assert_eq!(next.relation_order.len(), 0);
}

#[test]
fn a_deleted_column_leaves_the_relations_of_other_columns() {
    let mut minters = after_seeded();
    let (doc, a) = seeded();
    let (doc, spare) = add_column(&doc, &a, email(), &mut minters).unwrap();
    let (doc, b) = add_table(&doc, named("posts"), &mut minters);
    let relation = NewRelation {
        from: reference(&a, &first_column(&doc, &a)),
        to: reference(&b, &first_column(&doc, &b)),
        kind: RelationKind::OneToMany,
    };
    let (doc, kept) = add_relation(&doc, relation, &mut minters).unwrap();
    let next = delete_column(&doc, &a, &spare).unwrap();
    assert_eq!(next.relation_order, [kept]);
}

#[test]
fn deleting_a_table_or_a_column_that_is_not_there_changes_nothing() {
    let (doc, table) = seeded();
    assert_eq!(delete_column(&doc, "missing", "c"), None);
    assert_eq!(delete_column(&doc, &table, "missing"), None);
}
