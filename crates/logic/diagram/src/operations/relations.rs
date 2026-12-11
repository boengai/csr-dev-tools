use crate::document::{ColumnRef, DiagramDocument, EditorRelation};
use crate::minters::IdMinters;
use crate::schema::{Extra, RelationId, RelationKind};

fn column_exists(doc: &DiagramDocument, reference: &ColumnRef) -> bool {
    doc.tables
        .get(&reference.table_id)
        .is_some_and(|table| table.columns.iter().any(|c| c.id == reference.column_id))
}

/// `cleanupDanglingRelations`: the document without the relations `dangling`
/// picks, and without those in the order that name no relation. The rest of
/// the document is as it was.
pub fn without_relations_where(
    doc: &DiagramDocument,
    dangling: impl Fn(&EditorRelation) -> bool,
) -> DiagramDocument {
    let mut next = doc.clone();
    next.relations.clear();
    next.relation_order.clear();
    for id in &doc.relation_order {
        let Some(relation) = doc.relations.get(id) else {
            continue;
        };
        if dangling(relation) {
            continue;
        }
        next.relations.insert(id.clone(), relation.clone());
        next.relation_order.push(id.clone());
    }
    next
}

/// A relation between two columns, from `from` to `to`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NewRelation {
    pub from: ColumnRef,
    pub to: ColumnRef,
    pub kind: RelationKind,
}

/// `addRelation`. `None` if either column is not in the document.
pub fn add_relation(
    doc: &DiagramDocument,
    input: NewRelation,
    minters: &mut dyn IdMinters,
) -> Option<(DiagramDocument, RelationId)> {
    if !column_exists(doc, &input.from) || !column_exists(doc, &input.to) {
        return None;
    }
    let id = minters.relation();
    let relation = EditorRelation {
        id: id.clone(),
        source: input.from,
        target: input.to,
        kind: input.kind,
        extra: Extra::new(),
    };
    let mut next = doc.clone();
    next.relations.insert(id.clone(), relation);
    next.relation_order.push(id.clone());
    Some((next, id))
}

/// The parts of a relation to change (`Partial<Omit<EditorRelation, 'id'>>`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RelationPatch {
    pub source: Option<ColumnRef>,
    pub target: Option<ColumnRef>,
    pub kind: Option<RelationKind>,
}

/// `updateRelation`. `None` for an id that is not a relation.
pub fn update_relation(
    doc: &DiagramDocument,
    id: &str,
    patch: RelationPatch,
) -> Option<DiagramDocument> {
    let mut next = doc.clone();
    let relation = next.relations.get_mut(id)?;
    if let Some(source) = patch.source {
        relation.source = source;
    }
    if let Some(target) = patch.target {
        relation.target = target;
    }
    if let Some(kind) = patch.kind {
        relation.kind = kind;
    }
    Some(next)
}

/// `deleteRelation`. `None` for an id that is not a relation.
pub fn delete_relation(doc: &DiagramDocument, id: &str) -> Option<DiagramDocument> {
    let mut next = doc.clone();
    next.relations.remove(id)?;
    next.relation_order.retain(|relation| relation != id);
    Some(next)
}
