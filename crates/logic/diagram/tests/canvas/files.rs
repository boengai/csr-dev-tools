use logic_diagram::{DiagramDocument, export_json, file_stem, imported_name, parse_text};

use crate::documents::related_tables;

#[test]
fn the_exported_json_is_the_schema_indented_by_two() {
    assert_eq!(
        export_json(&DiagramDocument::default()),
        "{\n  \"tables\": [],\n  \"relationships\": []\n}"
    );
    let document = related_tables();
    let text = export_json(&document);
    assert!(text.starts_with("{\n  \"tables\": [\n    {\n"));
    assert_eq!(
        parse_text(&text).ok(),
        serde_json::to_value(document.to_schema()).ok()
    );
}

#[test]
fn a_file_stem_keeps_ascii_letters_digits_dashes_and_underscores() {
    assert_eq!(file_stem("My Shop-v2_final"), "my_shop-v2_final");
    assert_eq!(file_stem("a/b\\c.d:é"), "a_b_c_d__");
    // One for each UTF-16 unit, so two for a character outside the basic plane.
    assert_eq!(file_stem("x😀"), "x__");
}

#[test]
fn an_imported_diagram_is_named_after_its_file() {
    assert_eq!(imported_name("shop.json"), "shop");
    assert_eq!(imported_name("shop.JSON"), "shop");
    assert_eq!(imported_name("shop.json.json"), "shop.json");
    assert_eq!(imported_name("shop.sql"), "shop.sql");
    assert_eq!(imported_name("json"), "json");
    assert_eq!(imported_name("éééé"), "éééé");
}
