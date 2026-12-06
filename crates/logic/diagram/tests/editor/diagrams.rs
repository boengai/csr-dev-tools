//! `listDiagrams`, `newDiagram`, `deleteDiagram`, `renameDiagram`,
//! `subscribeToIndex`, `bootstrap` and `loadDiagram`.

use logic_diagram::{DiagramDocument, DiagramStorage, MemoryStorage};

use logic_diagram::operations::tables::NewTable;

use crate::rig::{counter, entry, rig, saved};

#[test]
fn the_list_is_the_index_of_storage() {
    let (rig, memory) = rig();
    memory
        .save_index(&[entry("a", "A", "2026-05-13T00:00:00Z")])
        .unwrap();
    assert_eq!(
        rig.editor.list_diagrams(),
        [entry("a", "A", "2026-05-13T00:00:00Z")]
    );
}

#[test]
fn a_new_diagram_is_untitled_when_the_index_is_empty() {
    let (mut rig, _) = rig();
    rig.editor.new_diagram();
    assert_eq!(rig.editor.document().diagram_name, "Untitled Diagram");
}

#[test]
fn a_new_diagram_counts_up_from_the_names_that_are_taken() {
    let (mut rig, memory) = rig();
    saved(
        &memory,
        &[
            ("a", "Untitled Diagram", ""),
            ("b", "Untitled Diagram 2", ""),
        ],
    );
    rig.editor.new_diagram();
    assert_eq!(rig.editor.document().diagram_name, "Untitled Diagram 3");
}

#[test]
fn a_new_diagram_takes_the_first_free_number_not_the_next_after_the_highest() {
    let (mut rig, memory) = rig();
    saved(
        &memory,
        &[
            ("a", "Untitled Diagram", ""),
            ("c", "Untitled Diagram 3", ""),
        ],
    );
    rig.editor.new_diagram();
    assert_eq!(rig.editor.document().diagram_name, "Untitled Diagram 2");
}

#[test]
fn a_new_diagram_has_no_id_so_that_the_next_save_makes_one() {
    let (mut rig, _) = rig();
    rig.editor.replace_document(DiagramDocument {
        diagram_id: Some("pre-existing".into()),
        ..DiagramDocument::default()
    });
    rig.editor.new_diagram();
    assert_eq!(rig.editor.document().diagram_id, None);
    assert!(!rig.editor.autosave_pending());
}

#[test]
fn a_deleted_diagram_is_gone_from_storage() {
    let (mut rig, memory) = rig();
    saved(&memory, &[("d1", "X", "")]);
    rig.editor.delete_diagram("d1");
    assert_eq!(memory.load_index().len(), 0);
    assert_eq!(memory.load_diagram("d1"), None);
}

#[test]
fn deleting_the_open_diagram_empties_the_document() {
    let (mut rig, memory) = rig();
    saved(&memory, &[("d1", "X", "")]);
    rig.editor.load_diagram("d1");
    assert_eq!(rig.editor.document().diagram_id.as_deref(), Some("d1"));
    rig.editor.delete_diagram("d1");
    assert_eq!(rig.editor.document().diagram_id, None);
    assert_eq!(rig.editor.document().table_order.len(), 0);
}

#[test]
fn deleting_another_diagram_leaves_the_open_one() {
    let (mut rig, memory) = rig();
    saved(&memory, &[("d1", "A", ""), ("d2", "B", "")]);
    rig.editor.load_diagram("d1");
    rig.editor.delete_diagram("d2");
    assert_eq!(rig.editor.document().diagram_id.as_deref(), Some("d1"));
    assert_eq!(memory.load_diagram("d2"), None);
}

#[test]
fn a_diagram_is_renamed_in_the_index() {
    let (mut rig, memory) = rig();
    saved(&memory, &[("d1", "Old", "")]);
    rig.editor.rename_diagram("d1", "New");
    assert_eq!(memory.load_index()[0].name, "New");
}

#[test]
fn a_name_is_trimmed_as_javascript_trims_it() {
    let (mut rig, memory) = rig();
    saved(&memory, &[("d1", "Old", "")]);
    rig.editor
        .rename_diagram("d1", "\u{feff}\u{a0} New \u{2003}\n");
    assert_eq!(memory.load_index()[0].name, "New");
    rig.editor.rename_diagram("d1", "\u{85}Edge\u{85}");
    assert_eq!(memory.load_index()[0].name, "\u{85}Edge\u{85}");
}

#[test]
fn renaming_the_open_diagram_renames_the_document() {
    let (mut rig, memory) = rig();
    saved(&memory, &[("d1", "Old", "")]);
    rig.editor.load_diagram("d1");
    rig.editor.rename_diagram("d1", "Renamed");
    assert_eq!(rig.editor.document().diagram_name, "Renamed");
    assert!(!rig.editor.autosave_pending());
}

#[test]
fn a_blank_name_and_an_id_that_is_not_listed_are_ignored() {
    let (mut rig, memory) = rig();
    saved(&memory, &[("d1", "Old", "")]);
    let (count, bump) = counter();
    rig.editor.subscribe_to_index(move |_| bump());
    rig.editor.rename_diagram("d1", "   ");
    rig.editor.rename_diagram("nope", "New");
    assert_eq!(memory.load_index()[0].name, "Old");
    assert_eq!(count.get(), 0);
}

#[test]
fn index_subscribers_are_told_after_a_rename_and_a_delete() {
    let (mut rig, memory) = rig();
    saved(&memory, &[("d1", "X", "")]);
    let (count, bump) = counter();
    rig.editor.subscribe_to_index(move |_| bump());
    rig.editor.rename_diagram("d1", "Y");
    assert_eq!(count.get(), 1);
    rig.editor.delete_diagram("d1");
    assert_eq!(count.get(), 2);
}

#[test]
fn an_index_subscriber_that_has_left_is_not_told() {
    let (mut rig, memory) = rig();
    saved(&memory, &[("d1", "X", "")]);
    let (count, bump) = counter();
    let subscription = rig.editor.subscribe_to_index(move |_| bump());
    rig.editor.unsubscribe(subscription);
    rig.editor.rename_diagram("d1", "Y");
    assert_eq!(count.get(), 0);
}

#[test]
fn the_diagram_saved_last_is_opened_at_the_start() {
    let (mut rig, memory) = rig();
    saved(
        &memory,
        &[
            ("d1", "Old One", "2026-05-01T00:00:00Z"),
            ("d2", "Recent", "2026-05-10T00:00:00Z"),
        ],
    );
    rig.editor.bootstrap();
    assert_eq!(rig.editor.document().diagram_id.as_deref(), Some("d2"));
    assert_eq!(rig.editor.document().diagram_name, "Recent");
    assert!(!rig.editor.autosave_pending());
}

#[test]
fn of_diagrams_saved_at_the_same_time_the_first_is_opened() {
    let (mut rig, memory) = rig();
    saved(
        &memory,
        &[
            ("d1", "A", "same"),
            ("d2", "B", "same"),
            ("d3", "C", "earlier"),
        ],
    );
    rig.editor.bootstrap();
    assert_eq!(rig.editor.document().diagram_id.as_deref(), Some("d1"));
}

#[test]
fn nothing_is_opened_at_the_start_when_nothing_is_saved() {
    let (mut rig, _) = rig();
    let (count, bump) = counter();
    rig.editor.subscribe(move |_| bump());
    rig.editor.bootstrap();
    assert_eq!(count.get(), 0);
}

#[test]
fn an_opened_diagram_has_its_id_and_the_name_the_index_gives_it() {
    let (mut rig, memory) = rig();
    saved(&memory, &[("d1", "My Schema", "")]);
    rig.editor.load_diagram("d1");
    let doc = rig.editor.document();
    assert_eq!(
        (doc.diagram_id.as_deref(), doc.diagram_name.as_str()),
        (Some("d1"), "My Schema")
    );
    assert_eq!(doc.table_order, ["t1"]);
    assert_eq!(doc.tables["t1"].name, "users");
}

#[test]
fn a_diagram_whose_index_entry_is_gone_is_opened_with_the_default_name() {
    let (mut rig, memory) = rig();
    memory
        .save_diagram("d1", &crate::rig::users_schema())
        .unwrap();
    rig.editor.load_diagram("d1");
    assert_eq!(rig.editor.document().diagram_name, "Untitled Diagram");
}

#[test]
fn opening_a_diagram_that_is_not_saved_changes_nothing() {
    let (mut rig, _) = rig();
    let (count, bump) = counter();
    rig.editor.subscribe(move |_| bump());
    rig.editor.load_diagram("missing");
    assert_eq!(count.get(), 0);
    assert_eq!(rig.editor.document().diagram_id, None);
}

#[test]
fn an_editor_can_start_from_a_document() {
    let document = DiagramDocument {
        diagram_name: "Given".into(),
        ..DiagramDocument::default()
    };
    let parts = logic_diagram::EditorParts {
        storage: Box::new(MemoryStorage::default()),
        codecs: Box::new(crate::fake_codecs::FakeCodecs),
        minters: Box::new(logic_diagram::SequentialMinters::default()),
        clock: Box::new(String::new),
    };
    let editor = logic_diagram::DiagramEditor::with_document(parts, document.clone());
    assert_eq!(editor.document(), &document);
}

#[test]
fn a_subscription_ends_alone() {
    let (mut rig, _) = rig();
    let (first, on_first) = counter();
    let (second, on_second) = counter();
    let one = rig.editor.subscribe(move |_| on_first());
    rig.editor.subscribe(move |_| on_second());
    rig.editor.unsubscribe(one);
    rig.editor.add_table(NewTable {
        name: "a".to_owned(),
        position: None,
    });
    assert_eq!((first.get(), second.get()), (0, 1));
}
