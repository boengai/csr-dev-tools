//! `defaults.spec.ts`, `id-minters.spec.ts`, `layout.spec.ts`, `state.spec.ts`
//! and `projections.spec.ts`.

use logic_diagram::operations::tables::move_table;
use logic_diagram::{
    ColumnType, DEFAULT_DIAGRAM_NAME, DbmlSource, DiagramDocument, HandleKind, Position,
    RelationKind, SequentialMinters, StorageFailure, StorageStatus, TimestampMinters,
    column_handle_id, default_column, diagram_id, document_to_flow, grid_positions,
    parse_column_handle_id,
};

use crate::documents::related_tables;

#[test]
fn a_default_column_has_the_name_given_and_is_nullable() {
    let column = default_column("email", false, &mut SequentialMinters::default());
    assert_eq!(column.name, "email");
    assert_eq!(column.column_type, ColumnType::Varchar);
    let flags = &column.constraints;
    assert!(!flags.is_primary_key);
    assert!(flags.is_nullable);
    assert!(!flags.is_unique);
    assert!(!flags.is_foreign_key);
}

#[test]
fn a_default_primary_key_column_is_an_unique_int_that_is_not_nullable() {
    let column = default_column("id", true, &mut SequentialMinters::default());
    assert_eq!(column.name, "id");
    assert_eq!(column.column_type, ColumnType::Int);
    let flags = &column.constraints;
    assert!(flags.is_primary_key);
    assert!(!flags.is_nullable);
    assert!(flags.is_unique);
    assert!(!flags.is_foreign_key);
}

#[test]
fn a_default_column_takes_its_id_from_the_minter() {
    let mut minters = SequentialMinters::default();
    assert_eq!(default_column("a", false, &mut minters).id, "c_1");
    assert_eq!(default_column("b", false, &mut minters).id, "c_2");
}

#[test]
fn the_thirteen_column_types_are_main_s_in_its_order() {
    let names: Vec<&str> = ColumnType::ALL.iter().map(ColumnType::as_str).collect();
    assert_eq!(
        names,
        [
            "INT",
            "BIGINT",
            "SERIAL",
            "VARCHAR",
            "TEXT",
            "BOOLEAN",
            "DATE",
            "TIMESTAMP",
            "FLOAT",
            "DECIMAL",
            "UUID",
            "JSON",
            "BLOB"
        ]
    );
}

#[test]
fn sequential_minters_count_each_kind_on_its_own() {
    use logic_diagram::IdMinters;
    let mut minters = SequentialMinters::default();
    assert_eq!(minters.table(), "t_1");
    assert_eq!(minters.table(), "t_2");
    assert_eq!(minters.column(), "c_1");
    assert_eq!(minters.column(), "c_2");
    assert_eq!(minters.relation(), "r_1");
    assert_eq!(minters.table(), "t_3");
    assert_eq!(SequentialMinters::default().table(), "t_1");
}

#[test]
fn timestamp_minters_make_prefixed_base_36_ids_that_count_per_kind() {
    use logic_diagram::IdMinters;
    let mut minters = TimestampMinters::new(|| 1_795_770_000_000);
    assert_eq!(minters.table(), "t_mwyr3c00_1");
    assert_eq!(minters.table(), "t_mwyr3c00_2");
    assert_eq!(minters.column(), "c_mwyr3c00_1");
    assert_eq!(minters.relation(), "r_mwyr3c00_1");
    for _ in 0..40 {
        minters.table();
    }
    assert_eq!(minters.table(), "t_mwyr3c00_17");
}

#[test]
fn a_diagram_id_is_the_time_and_six_base_36_characters() {
    assert_eq!(
        diagram_id(1_795_770_000_000, u64::MAX),
        "1795770000000-3w5e11"
    );
    assert_ne!(diagram_id(1, 2), diagram_id(1, 3));
    assert_eq!(diagram_id(5, 0), "5-0");
}

#[test]
fn the_grid_has_no_position_for_no_count_and_the_origin_for_one() {
    assert_eq!(grid_positions(0).len(), 0);
    assert_eq!(grid_positions(1), [Position { x: 0.0, y: 0.0 }]);
}

#[test]
fn the_grid_has_three_columns_600_across_and_550_down() {
    let at = |x: f64, y: f64| Position { x, y };
    assert_eq!(
        grid_positions(4),
        [
            at(0.0, 0.0),
            at(600.0, 0.0),
            at(1200.0, 0.0),
            at(0.0, 550.0)
        ]
    );
    let seven = grid_positions(7);
    assert_eq!(seven.len(), 7);
    assert_eq!(seven.get(5), Some(&at(1200.0, 550.0)));
    assert_eq!(seven.get(6), Some(&at(0.0, 1100.0)));
}

#[test]
fn the_grid_has_a_place_for_each_item_and_none_twice() {
    for count in [0, 1, 3, 5, 9, 12] {
        let positions = grid_positions(count);
        assert_eq!(positions.len(), count);
        let keys: std::collections::BTreeSet<String> = positions
            .iter()
            .map(|p| format!("{},{}", p.x, p.y))
            .collect();
        assert_eq!(keys.len(), count);
    }
}

#[test]
fn an_initial_document_is_empty_and_has_the_default_name() {
    let doc = DiagramDocument::default();
    assert_eq!(doc.diagram_id, None);
    assert_eq!(doc.diagram_name, DEFAULT_DIAGRAM_NAME);
    assert_eq!(doc.tables.len() + doc.table_order.len(), 0);
    assert_eq!(doc.relations.len() + doc.relation_order.len(), 0);
    assert_eq!(doc.dbml_text, "");
    assert_eq!(doc.dbml_source, DbmlSource::Diagram);
    assert_eq!(doc.dbml_errors.len(), 0);
}

#[test]
fn a_document_projects_to_a_node_for_each_table_and_an_edge_for_each_relation() {
    let flow = document_to_flow(&related_tables());
    assert_eq!(flow.nodes.len(), 2);
    let users = &flow.nodes[0];
    assert_eq!(
        (users.id.as_str(), users.table_name.as_str()),
        ("t_1", "users")
    );
    assert_eq!(users.position, Position { x: 40.0, y: 40.0 });
    let edge = &flow.edges[0];
    assert_eq!(
        (edge.id.as_str(), edge.source.as_str(), edge.target.as_str()),
        ("r_1", "t_1", "t_2")
    );
    assert_eq!(edge.relation_type, RelationKind::OneToMany);
    assert_eq!(
        (
            edge.source_column_id.as_str(),
            edge.target_column_id.as_str()
        ),
        ("c_1", "c_3")
    );
    assert_eq!(edge.source_handle, "t_1-c_1-source");
    assert_eq!(edge.target_handle, "t_2-c_3-target");
}

#[test]
fn the_projection_keeps_the_order_of_the_document_and_leaves_out_a_missing_table() {
    let mut doc = related_tables();
    doc.table_order = vec!["t_2".into(), "gone".into(), "t_1".into()];
    doc.relation_order.insert(0, "gone".into());
    let flow = document_to_flow(&doc);
    let ids: Vec<&str> = flow.nodes.iter().map(|n| n.id.as_str()).collect();
    assert_eq!(ids, ["t_2", "t_1"]);
    assert_eq!(flow.edges.len(), 1);
}

#[test]
fn a_moved_table_is_projected_where_it_moved_to() {
    let moved = move_table(&related_tables(), "t_2", Position { x: 50.0, y: 60.0 }).unwrap();
    assert_eq!(
        document_to_flow(&moved).nodes[1].position,
        Position { x: 50.0, y: 60.0 }
    );
}

#[test]
fn a_column_handle_id_is_read_back_by_its_table_and_kind() {
    let handle = column_handle_id("t-1", "c-2", HandleKind::Source);
    assert_eq!(handle, "t-1-c-2-source");
    assert_eq!(
        parse_column_handle_id(&handle, "t-1", HandleKind::Source),
        Some("c-2".into())
    );
    assert_eq!(column_handle_id("t", "c", HandleKind::Target), "t-c-target");
}

#[test]
fn a_handle_of_another_table_or_kind_has_no_column() {
    assert_eq!(
        parse_column_handle_id("t1-c1-source", "t2", HandleKind::Source),
        None
    );
    assert_eq!(
        parse_column_handle_id("t1-c1-source", "t1", HandleKind::Target),
        None
    );
    assert_eq!(
        parse_column_handle_id("t1--source", "t1", HandleKind::Source),
        None
    );
    assert_eq!(
        parse_column_handle_id("t1-source", "t1", HandleKind::Source),
        None
    );
}

#[test]
fn a_type_is_read_back_from_its_text_and_one_that_is_unknown_is_kept() {
    for known in &ColumnType::ALL {
        assert_eq!(&ColumnType::from_text(known.as_str()), known);
    }
    let other = ColumnType::from_text("citext");
    assert_eq!(other, ColumnType::Other("citext".to_owned()));
    assert_eq!(other.as_str(), "citext");
}

#[test]
fn a_relation_kind_is_written_as_main_writes_it_and_an_unknown_one_is_kept() {
    let kinds = [
        (RelationKind::OneToOne, "1:1"),
        (RelationKind::OneToMany, "1:N"),
        (RelationKind::ManyToMany, "N:M"),
        (RelationKind::Other("0:1".to_owned()), "0:1"),
    ];
    for (kind, text) in kinds {
        assert_eq!(kind.as_str(), text);
        assert_eq!(RelationKind::from_text(text), kind);
    }
}

#[test]
fn a_failed_write_is_the_status_it_leaves() {
    assert_eq!(StorageStatus::default(), StorageStatus::Ok);
    assert_eq!(
        StorageStatus::from(StorageFailure::Full),
        StorageStatus::Full
    );
    assert_eq!(
        StorageStatus::from(StorageFailure::Unavailable),
        StorageStatus::Unavailable
    );
}
