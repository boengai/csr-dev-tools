//! `operations/tables.spec.ts`.

use logic_diagram::operations::columns::add_column;
use logic_diagram::operations::relations::{NewRelation, add_relation};
use logic_diagram::operations::tables::{
    NewTable, add_table, delete_table, move_table, rename_table,
};
use logic_diagram::{DiagramDocument, Position, RelationKind, SequentialMinters};

use crate::documents::{first_column, named, reference};

#[test]
fn a_table_is_added_to_the_end_of_the_order() {
    let (doc, id) = add_table(
        &DiagramDocument::default(),
        named("users"),
        &mut SequentialMinters::default(),
    );
    assert_eq!(id, "t_1");
    assert_eq!(doc.tables[&id].name, "users");
    assert_eq!(doc.table_order, ["t_1"]);
}

#[test]
fn a_table_is_put_where_it_is_given() {
    let input = NewTable {
        name: "users".into(),
        position: Some(Position { x: 50.0, y: 75.0 }),
    };
    let (doc, id) = add_table(
        &DiagramDocument::default(),
        input,
        &mut SequentialMinters::default(),
    );
    assert_eq!(doc.tables[&id].position, Position { x: 50.0, y: 75.0 });
}

#[test]
fn a_table_without_a_position_goes_to_the_next_place_of_a_grid_of_four() {
    let mut minters = SequentialMinters::default();
    let mut doc = DiagramDocument::default();
    for _ in 0..6 {
        doc = add_table(&doc, named("t"), &mut minters).0;
    }
    let at = |id: &str| doc.tables[id].position;
    assert_eq!(at("t_1"), Position { x: 40.0, y: 40.0 });
    assert_eq!(at("t_2"), Position { x: 340.0, y: 40.0 });
    assert_eq!(at("t_4"), Position { x: 940.0, y: 40.0 });
    assert_eq!(at("t_5"), Position { x: 40.0, y: 290.0 });
    assert_eq!(at("t_6"), Position { x: 340.0, y: 290.0 });
}

#[test]
fn a_new_table_has_a_primary_key_column() {
    let (doc, id) = add_table(
        &DiagramDocument::default(),
        named("users"),
        &mut SequentialMinters::default(),
    );
    let columns = &doc.tables[&id].columns;
    assert_eq!(columns.len(), 1);
    assert!(columns[0].constraints.is_primary_key);
    assert_eq!(columns[0].id, "c_1");
    assert_eq!(columns[0].name, "id");
}

#[test]
fn adding_a_table_leaves_the_document_it_started_from_as_it_was() {
    let before = DiagramDocument::default();
    add_table(&before, named("users"), &mut SequentialMinters::default());
    assert_eq!(before, DiagramDocument::default());
}

#[test]
fn a_table_is_renamed() {
    let (doc, id) = add_table(
        &DiagramDocument::default(),
        named("old"),
        &mut SequentialMinters::default(),
    );
    let next = rename_table(&doc, &id, "new").unwrap();
    assert_eq!(next.tables[&id].name, "new");
    assert_eq!(doc.tables[&id].name, "old");
}

#[test]
fn renaming_a_table_that_is_not_there_changes_nothing() {
    assert_eq!(
        rename_table(&DiagramDocument::default(), "missing", "x"),
        None
    );
}

#[test]
fn a_table_is_moved_and_the_document_it_started_from_is_not() {
    let (doc, id) = add_table(
        &DiagramDocument::default(),
        named("a"),
        &mut SequentialMinters::default(),
    );
    let next = move_table(&doc, &id, Position { x: 999.0, y: 888.0 }).unwrap();
    assert_eq!(next.tables[&id].position, Position { x: 999.0, y: 888.0 });
    assert_ne!(doc.tables[&id].position, Position { x: 999.0, y: 888.0 });
}

#[test]
fn moving_a_table_that_is_not_there_changes_nothing() {
    assert_eq!(
        move_table(&DiagramDocument::default(), "missing", Position::default()),
        None
    );
}

#[test]
fn a_deleted_table_is_gone_from_the_order() {
    let (doc, id) = add_table(
        &DiagramDocument::default(),
        named("a"),
        &mut SequentialMinters::default(),
    );
    let next = delete_table(&doc, &id).unwrap();
    assert!(!next.tables.contains_key(&id));
    assert!(!next.table_order.contains(&id));
}

#[test]
fn deleting_a_table_deletes_the_relations_that_touch_it() {
    let mut minters = SequentialMinters::default();
    let (doc, a) = add_table(&DiagramDocument::default(), named("a"), &mut minters);
    let (doc, b) = add_table(&doc, named("b"), &mut minters);
    let relation = NewRelation {
        from: reference(&a, &first_column(&doc, &a)),
        to: reference(&b, &first_column(&doc, &b)),
        kind: RelationKind::OneToMany,
    };
    let (doc, _) = add_relation(&doc, relation, &mut minters).unwrap();
    let next = delete_table(&doc, &a).unwrap();
    assert_eq!(next.relations.len(), 0);
    assert_eq!(next.relation_order.len(), 0);
    assert_eq!(next.table_order, [b]);
}

#[test]
fn deleting_a_table_keeps_the_relations_that_do_not_touch_it() {
    let mut minters = SequentialMinters::default();
    let (doc, a) = add_table(&DiagramDocument::default(), named("a"), &mut minters);
    let (doc, b) = add_table(&doc, named("b"), &mut minters);
    let (doc, c) = add_table(&doc, named("c"), &mut minters);
    let join = |from: &str, to: &str, doc: &DiagramDocument| NewRelation {
        from: reference(from, &first_column(doc, from)),
        to: reference(to, &first_column(doc, to)),
        kind: RelationKind::OneToOne,
    };
    let (doc, _) = add_relation(&doc, join(&a, &b, &doc), &mut minters).unwrap();
    let (doc, kept) = add_relation(&doc, join(&b, &c, &doc), &mut minters).unwrap();
    let next = delete_table(&doc, &a).unwrap();
    assert_eq!(next.relation_order, [kept]);
}

#[test]
fn deleting_a_table_that_is_not_there_changes_nothing() {
    assert_eq!(delete_table(&DiagramDocument::default(), "missing"), None);
}

#[test]
fn a_column_added_to_a_table_is_not_a_table() {
    let (doc, id) = add_table(
        &DiagramDocument::default(),
        named("a"),
        &mut SequentialMinters::default(),
    );
    let column = logic_diagram::default_column("x", false, &mut SequentialMinters::default());
    let (next, column_id) =
        add_column(&doc, &id, column, &mut SequentialMinters::default()).unwrap();
    assert_eq!(next.table_order.len(), 1);
    assert_eq!(next.tables[&id].columns.len(), 2);
    assert_eq!(column_id, "c_1");
}
