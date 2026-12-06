//! Documents the specs start from.

use logic_diagram::operations::columns::add_column;
use logic_diagram::operations::relations::{NewRelation, add_relation};
use logic_diagram::operations::tables::{NewTable, add_table};
use logic_diagram::{ColumnRef, DiagramDocument, RelationKind, SequentialMinters, default_column};

pub(crate) fn named(name: &str) -> NewTable {
    NewTable {
        name: name.to_owned(),
        position: None,
    }
}

pub(crate) fn first_column(doc: &DiagramDocument, table: &str) -> String {
    doc.tables[table].columns[0].id.clone()
}

pub(crate) fn reference(table: &str, column: &str) -> ColumnRef {
    ColumnRef {
        table_id: table.to_owned(),
        column_id: column.to_owned(),
    }
}

/// `users` and `posts`, `posts` with a `user_id` column, and a 1:N relation
/// from `users.id` to `posts.user_id`: the document of the export and
/// lifecycle specs. The ids are `t_1`, `t_2`, `c_1`, `c_2`, `c_3` and `r_1`.
pub(crate) fn related_tables() -> DiagramDocument {
    let mut minters = SequentialMinters::default();
    let (doc, users) = add_table(&DiagramDocument::default(), named("users"), &mut minters);
    let (doc, posts) = add_table(&doc, named("posts"), &mut minters);
    let column = default_column("user_id", false, &mut SequentialMinters::default());
    let (doc, user_id) = add_column(&doc, &posts, column, &mut minters).unwrap();
    let relation = NewRelation {
        from: reference(&users, &first_column(&doc, &users)),
        to: reference(&posts, &user_id),
        kind: RelationKind::OneToMany,
    };
    add_relation(&doc, relation, &mut minters).unwrap().0
}
