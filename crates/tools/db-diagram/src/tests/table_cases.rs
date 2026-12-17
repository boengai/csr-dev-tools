//! `TableNode.dom.spec.tsx`: the table `users` with an `email` column.

use std::cell::Cell;
use std::rc::Rc;

use dioxus::prelude::*;
use logic_diagram::operations::tables::NewTable;
use logic_diagram::{ColumnType, MemoryStorage, TableColumn, default_column};

use super::dom::{Drawn, editor};
use crate::canvas::node::TableCard;
use crate::canvas::use_canvas_state;
use crate::session::{Session, use_session_over};

thread_local! {
    static SESSION: Cell<Option<Session>> = const { Cell::new(None) };
}

fn email() -> TableColumn {
    let mut column = default_column(
        "email",
        false,
        &mut logic_diagram::SequentialMinters::default(),
    );
    column.column_type = ColumnType::Text;
    column.constraints.is_unique = true;
    column
}

/// The card of the one table, drawn again as the document changes.
fn card() -> Element {
    let session = use_session_over(|| editor(&Rc::new(MemoryStorage::default())));
    use_context_provider(|| session);
    let canvas = use_canvas_state(session);
    use_context_provider(|| canvas);
    SESSION.set(Some(session));
    use_hook(|| {
        session.edit(|editor| {
            let table = editor.add_table(NewTable {
                name: "users".to_owned(),
                position: None,
            });
            editor.add_column(&table, email());
        });
    });
    let document = session.document.read();
    let Some(table) = document.tables.values().next() else {
        return rsx! {};
    };
    rsx! {
        TableCard {
            id: table.id.clone(),
            name: table.name.clone(),
            columns: table.columns.clone(),
        }
    }
}

fn columns() -> Vec<TableColumn> {
    SESSION.get().map_or_default(|session| {
        session.read(|editor| {
            editor
                .document()
                .tables
                .values()
                .flat_map(|table| table.columns.clone())
                .collect()
        })
    })
}

#[test]
fn labels_each_column_row_input() {
    let drawn = Drawn::new(card);
    let rows = drawn.vdom.in_scope(ScopeId::ROOT, columns).len();
    assert!(rows > 0);
    let mut names = Vec::new();
    for number in 1..=rows {
        let input = drawn
            .page
            .with("aria-label", &format!("Column {number} name"));
        assert_eq!(input.len(), 1);
        names.extend(drawn.page.attribute(input[0], "name"));
        let types = drawn
            .page
            .with("aria-label", &format!("Column {number} type"));
        assert_ne!(types.len(), 0);
    }
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), rows);
}

#[test]
fn exposes_constraint_toggles_as_pressed_or_unpressed_buttons() {
    let drawn = Drawn::new(card);
    let rows = drawn.vdom.in_scope(ScopeId::ROOT, columns).len();
    let pressed = |name: &str| {
        let toggle = drawn.page.with("aria-label", name)[rows - 1];
        drawn.page.attribute(toggle, "aria-pressed")
    };
    assert_eq!(pressed("Unique"), Some("true"));
    assert_eq!(pressed("Primary key"), Some("false"));
    assert_eq!(drawn.page.with("aria-label", "Foreign key").len(), rows);
    assert_eq!(drawn.page.with("aria-label", "Not null").len(), rows);
}

#[test]
fn dispatches_edits_straight_to_the_editor_with_its_node_id() {
    let mut drawn = Drawn::new(card);
    let before = drawn.vdom.in_scope(ScopeId::ROOT, columns);
    let last = before.len();
    let input = drawn
        .page
        .with("aria-label", &format!("Column {last} name"))[0];
    drawn.input(input, "mail");
    let renamed = drawn.vdom.in_scope(ScopeId::ROOT, columns);
    assert_eq!(renamed[last - 1].id, before[last - 1].id);
    assert_eq!(renamed[last - 1].name, "mail");
    let delete = drawn
        .page
        .with("aria-label", &format!("Delete column {last}"))[0];
    drawn.click(delete);
    assert_eq!(
        drawn.vdom.in_scope(ScopeId::ROOT, columns),
        before[..last - 1]
    );
}
