//! `operations/relations.spec.ts`.

use logic_diagram::operations::relations::{
    NewRelation, RelationPatch, add_relation, delete_relation, update_relation,
};
use logic_diagram::operations::tables::add_table;
use logic_diagram::{ColumnRef, DiagramDocument, RelationKind, SequentialMinters};

use crate::documents::{first_column, named, reference};

struct Seed {
    doc: DiagramDocument,
    minters: SequentialMinters,
    from: ColumnRef,
    to: ColumnRef,
}

fn two_tables() -> Seed {
    let mut minters = SequentialMinters::default();
    let (doc, a) = add_table(&DiagramDocument::default(), named("users"), &mut minters);
    let (doc, b) = add_table(&doc, named("posts"), &mut minters);
    let (from, to) = (
        reference(&a, &first_column(&doc, &a)),
        reference(&b, &first_column(&doc, &b)),
    );
    Seed {
        doc,
        minters,
        from,
        to,
    }
}

fn related(seed: &mut Seed, kind: RelationKind) -> (DiagramDocument, String) {
    let input = NewRelation {
        from: seed.from.clone(),
        to: seed.to.clone(),
        kind,
    };
    add_relation(&seed.doc, input, &mut seed.minters).unwrap()
}

#[test]
fn a_relation_is_added_to_the_end_of_the_order() {
    let mut seed = two_tables();
    let (doc, id) = related(&mut seed, RelationKind::OneToMany);
    assert_eq!(id, "r_1");
    assert_eq!(doc.relations[&id].kind, RelationKind::OneToMany);
    assert_eq!(doc.relations[&id].source, seed.from);
    assert_eq!(doc.relations[&id].target, seed.to);
    assert_eq!(doc.relation_order, [id]);
}

#[test]
fn a_relation_to_a_column_that_is_not_there_is_not_added() {
    let mut seed = two_tables();
    let input = NewRelation {
        from: seed.from.clone(),
        to: reference(&seed.to.table_id, "missing"),
        kind: RelationKind::OneToMany,
    };
    assert_eq!(add_relation(&seed.doc, input, &mut seed.minters), None);
    let input = NewRelation {
        from: reference("missing", &seed.from.column_id),
        to: seed.to.clone(),
        kind: RelationKind::OneToMany,
    };
    assert_eq!(add_relation(&seed.doc, input, &mut seed.minters), None);
}

#[test]
fn a_relation_that_is_not_added_does_not_use_an_id() {
    let mut seed = two_tables();
    let input = NewRelation {
        from: reference("missing", "x"),
        to: seed.to.clone(),
        kind: RelationKind::OneToOne,
    };
    assert_eq!(add_relation(&seed.doc, input, &mut seed.minters), None);
    assert_eq!(related(&mut seed, RelationKind::OneToOne).1, "r_1");
}

#[test]
fn the_kind_of_a_relation_is_patched() {
    let mut seed = two_tables();
    let (doc, id) = related(&mut seed, RelationKind::OneToMany);
    let patch = RelationPatch {
        kind: Some(RelationKind::ManyToMany),
        ..RelationPatch::default()
    };
    let next = update_relation(&doc, &id, patch).unwrap();
    assert_eq!(next.relations[&id].kind, RelationKind::ManyToMany);
    assert_eq!(next.relations[&id].source, seed.from);
}

#[test]
fn the_ends_of_a_relation_are_patched() {
    let mut seed = two_tables();
    let (doc, id) = related(&mut seed, RelationKind::OneToMany);
    let patch = RelationPatch {
        source: Some(seed.to.clone()),
        target: Some(seed.from.clone()),
        ..RelationPatch::default()
    };
    let next = update_relation(&doc, &id, patch).unwrap();
    assert_eq!(next.relations[&id].source, seed.to);
    assert_eq!(next.relations[&id].target, seed.from);
}

#[test]
fn updating_a_relation_that_is_not_there_changes_nothing() {
    let seed = two_tables();
    let patch = RelationPatch {
        kind: Some(RelationKind::OneToOne),
        ..RelationPatch::default()
    };
    assert_eq!(update_relation(&seed.doc, "missing", patch), None);
}

#[test]
fn a_deleted_relation_is_gone_from_the_order() {
    let mut seed = two_tables();
    let (doc, id) = related(&mut seed, RelationKind::OneToMany);
    let next = delete_relation(&doc, &id).unwrap();
    assert_eq!(next.relations.len(), 0);
    assert_eq!(next.relation_order.len(), 0);
}

#[test]
fn deleting_a_relation_that_is_not_there_changes_nothing() {
    assert_eq!(delete_relation(&two_tables().doc, "missing"), None);
}
