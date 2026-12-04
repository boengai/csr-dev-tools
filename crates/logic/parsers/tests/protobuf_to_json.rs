//! What Protobuf to JSON shows of a schema: the cases of `main`'s
//! `parsers-protobuf.spec.ts` and `protobuf-to-json.spec.ts`, over the typed
//! API the page reads.

#[cfg(test)]
mod protobuf_to_json_cases {
    use logic_parsers::{
        Entry, EntryKind, ProtobufSchemaInfo, detail, entries, is_blank, read_schema,
    };
    use serde_json::{Value, json};

    const SAMPLE_PROTO: &str = r#"
syntax = "proto3";

package example;

message Person {
  string name = 1;
  int32 age = 2;
  bool active = 3;
  repeated string tags = 4;
  Address address = 5;
  Status status = 6;
  map<string, string> metadata = 7;

  enum Status {
    UNKNOWN = 0;
    ACTIVE = 1;
    INACTIVE = 2;
  }
}

message Address {
  string street = 1;
  string city = 2;
  string zip_code = 3;
  string country = 4;
}

message Order {
  string order_id = 1;
  Person customer = 2;
  repeated OrderItem items = 3;
  double total = 4;
  int64 created_at = 5;
}

message OrderItem {
  string product_name = 1;
  int32 quantity = 2;
  float price = 3;
}

enum PaymentMethod {
  CREDIT_CARD = 0;
  DEBIT_CARD = 1;
  PAYPAL = 2;
  CRYPTO = 3;
}
"#;

    fn schema(source: &str) -> ProtobufSchemaInfo {
        read_schema(source).unwrap_or_else(|error| unreachable!("{error}"))
    }

    fn by_bytes(a: &str, b: &str) -> std::cmp::Ordering {
        a.cmp(b)
    }

    fn entry(schema: &ProtobufSchemaInfo, name: &str) -> Entry {
        entries(schema, by_bytes)
            .into_iter()
            .find(|entry| entry.name == name)
            .unwrap_or_else(|| unreachable!("no entry {name}"))
    }

    /// The JSON that Copy takes for the entry called `name`.
    fn sample(schema: &ProtobufSchemaInfo, name: &str) -> Value {
        let shown = detail(schema, &entry(schema, name))
            .and_then(Result::ok)
            .unwrap_or_else(|| unreachable!("no detail for {name}"));
        serde_json::from_str(&shown.copy).unwrap_or_else(|error| unreachable!("{error}"))
    }

    /// The parse result, as the page used to read it: the JSON of `schema`.
    fn as_json(schema: &ProtobufSchemaInfo) -> Value {
        serde_json::to_value(schema).unwrap_or_else(|error| unreachable!("{error}"))
    }

    #[test]
    fn parses_valid_proto3_with_messages_enums_and_nested_types() {
        let schema = schema(SAMPLE_PROTO);
        assert_eq!(schema.package.as_deref(), Some("example"));
        assert_eq!(schema.syntax.as_deref(), Some("proto3"));
        assert_eq!(schema.messages.len(), 4);
        assert_eq!(schema.enums.len(), 1);
    }

    #[test]
    fn an_invalid_proto_is_an_error() {
        let error = read_schema("message { invalid }").unwrap_err();
        assert_ne!(error.message, "");
    }

    #[test]
    fn a_syntax_error_has_a_line_number() {
        let invalid =
            "syntax = \"proto3\";\n\nmessage Test {\n  string name = 1;\n  invalid_syntax here;\n}";
        let error = read_schema(invalid).unwrap_err();
        assert_ne!(error.message, "");
        assert_eq!(error.line, Some(5));
        assert_eq!(
            error.to_string(),
            format!("Syntax error at line 5: {}", error.message)
        );
    }

    #[test]
    fn an_error_without_a_line_is_its_message() {
        let error = read_schema("message A { int32 a = 1 [").unwrap_err();
        assert_eq!(error.line, None);
        assert_eq!(error.to_string(), error.message);
    }

    #[test]
    fn an_empty_or_blank_string_is_an_error_with_no_line() {
        for source in ["", "   \n\n  "] {
            let error = read_schema(source).unwrap_err();
            assert!(error.message.contains("Empty input"), "{source:?}");
            assert_eq!(error.line, None);
        }
    }

    #[test]
    fn extracts_fields_with_their_types_rules_and_ids() {
        let schema = schema(SAMPLE_PROTO);
        let person = as_json(&schema)["messages"][0].clone();
        assert_eq!(person["name"], "Person");
        let fields = &person["fields"];
        assert_eq!(fields[0]["id"], 1);
        assert_eq!(fields[0]["isMap"], false);
        assert_eq!(fields[0]["name"], "name");
        assert_eq!(fields[0]["resolvedKind"], "scalar");
        assert_eq!(fields[0]["type"], "string");
        assert_eq!(fields[3]["id"], 4);
        assert_eq!(fields[3]["rule"], "repeated");
        assert_eq!(fields[6]["isMap"], true);
        assert_eq!(fields[6]["name"], "metadata");
    }

    #[test]
    fn extracts_enum_values() {
        let schema = schema(SAMPLE_PROTO);
        let payment = &as_json(&schema)["enums"][0];
        assert_eq!(payment["name"], "PaymentMethod");
        assert_eq!(
            payment["values"],
            json!({"CREDIT_CARD": 0, "CRYPTO": 3, "DEBIT_CARD": 1, "PAYPAL": 2})
        );
    }

    #[test]
    fn nested_enums_are_kept_in_their_message() {
        let schema = schema(SAMPLE_PROTO);
        let person = &schema.messages[0];
        assert_eq!(person.nested_enums.len(), 1);
        assert_eq!(person.nested_enums[0].name, "Status");
    }

    #[test]
    fn reads_oneof_groups() {
        let schema = schema(
            "syntax = \"proto3\";\nmessage TestMessage {\n  oneof test_oneof {\n    string name = 1;\n    int32 id = 2;\n  }\n  string other = 3;\n}",
        );
        let message = &schema.messages[0];
        assert_eq!(message.oneofs.len(), 1);
        assert_eq!(message.oneofs[0].name, "testOneof");
        assert!(message.oneofs[0].field_names.contains(&"name".to_owned()));
        assert!(message.oneofs[0].field_names.contains(&"id".to_owned()));
    }

    #[test]
    fn reads_map_fields() {
        let schema = schema(
            "syntax = \"proto3\";\nmessage TestMessage {\n  map<string, int32> scores = 1;\n  map<int32, string> labels = 2;\n}",
        );
        let fields = &schema.messages[0].fields;
        assert!(fields.iter().all(|field| field.is_map));
        assert_eq!(fields[0].name, "scores");
        assert_eq!(fields[1].name, "labels");
    }

    #[test]
    fn reads_proto2() {
        let schema = schema(
            "syntax = \"proto2\";\nmessage LegacyMessage {\n  required string name = 1;\n  optional int32 age = 2;\n  repeated string tags = 3;\n}",
        );
        assert_eq!(schema.syntax.as_deref(), Some("proto2"));
        assert_eq!(schema.messages.len(), 1);
        let fields = &schema.messages[0].fields;
        assert_eq!(fields[0].rule.as_deref(), Some("required"));
        assert_eq!(fields[1].rule.as_deref(), Some("optional"));
    }

    #[test]
    fn a_proto_without_a_package_has_none() {
        let schema = schema("syntax = \"proto3\";\nmessage Simple {\n  string value = 1;\n}");
        assert_eq!(schema.package, None);
    }

    #[test]
    fn a_sample_has_the_default_of_every_scalar_type() {
        let schema = schema(
            "syntax = \"proto3\";\nmessage AllScalars {\n  string s = 1;\n  bool b = 2;\n  int32 i32 = 3;\n  int64 i64 = 4;\n  uint32 u32 = 5;\n  uint64 u64 = 6;\n  sint32 si32 = 7;\n  sint64 si64 = 8;\n  fixed32 f32 = 9;\n  fixed64 f64 = 10;\n  sfixed32 sf32 = 11;\n  sfixed64 sf64 = 12;\n  float fl = 13;\n  double db = 14;\n  bytes bt = 15;\n}",
        );
        assert_eq!(
            sample(&schema, "AllScalars"),
            json!({
                "b": false, "bt": "", "db": 0, "f32": 0, "f64": "0", "fl": 0, "i32": 0,
                "i64": "0", "s": "", "sf32": 0, "sf64": "0", "si32": 0, "si64": "0",
                "u32": 0, "u64": "0",
            })
        );
    }

    fn person_sample() -> Value {
        json!({
            "active": false,
            "address": {"city": "", "country": "", "street": "", "zipCode": ""},
            "age": 0,
            "metadata": {},
            "name": "",
            "status": "UNKNOWN",
            "tags": [""],
        })
    }

    #[test]
    fn a_message_field_is_a_nested_object() {
        let order = sample(&schema(SAMPLE_PROTO), "Order");
        assert_eq!(order["customer"]["active"], false);
        assert_eq!(order["customer"]["age"], 0);
        assert_eq!(order["customer"]["name"], "");
        assert_eq!(order["customer"]["address"]["city"], "");
        assert_eq!(order["customer"]["address"]["country"], "");
        assert_eq!(order["customer"]["address"]["street"], "");
    }

    #[test]
    fn a_repeated_field_is_an_array() {
        assert_eq!(sample(&schema(SAMPLE_PROTO), "Person")["tags"], json!([""]));
    }

    #[test]
    fn a_repeated_message_field_is_an_array_of_objects() {
        assert_eq!(
            sample(&schema(SAMPLE_PROTO), "Order")["items"],
            json!([{"price": 0, "productName": "", "quantity": 0}])
        );
    }

    #[test]
    fn an_enum_field_is_the_first_value_name() {
        assert_eq!(sample(&schema(SAMPLE_PROTO), "Person")["status"], "UNKNOWN");
    }

    #[test]
    fn a_message_inside_itself_is_left_empty() {
        let schema = schema(
            "syntax = \"proto3\";\nmessage TreeNode {\n  string value = 1;\n  TreeNode left = 2;\n  TreeNode right = 3;\n}",
        );
        let node = sample(&schema, "TreeNode");
        assert_eq!(node["value"], "");
        assert_eq!(node["left"], json!({}));
        assert_eq!(node["right"], json!({}));
    }

    #[test]
    fn a_map_field_is_an_empty_object() {
        assert_eq!(
            sample(&schema(SAMPLE_PROTO), "Person")["metadata"],
            json!({})
        );
    }

    #[test]
    fn the_sample_of_person_and_of_order() {
        let schema = schema(SAMPLE_PROTO);
        assert_eq!(sample(&schema, "Person"), person_sample());
        assert_eq!(
            sample(&schema, "Order"),
            json!({
                "createdAt": "0",
                "customer": person_sample(),
                "items": [{"price": 0, "productName": "", "quantity": 0}],
                "orderId": "",
                "total": 0,
            })
        );
    }

    const EXAMPLE: &str = r"
syntax = 'proto3';
package ex;
enum Color { UNKNOWN = 0; RED = 1; }
message Address { string country = 1; Color color = 2; }
message Person {
  enum Status { UNKNOWN = 0; ACTIVE = 1; }
  string name = 1;
  Status status = 2;
  string code = 3;
  repeated Color favorites = 4;
  Address address = 5;
  map<string, string> metadata = 6;
}
";

    #[test]
    fn entries_list_messages_and_enums_nested_ones_included_sorted_by_name() {
        let schema = schema(EXAMPLE);
        let list: Vec<_> = entries(&schema, by_bytes)
            .into_iter()
            .map(|entry| (entry.kind, entry.name, entry.full_name))
            .collect();
        assert_eq!(
            list,
            [
                (EntryKind::Message, "Address".into(), ".ex.Address".into()),
                (EntryKind::Enum, "Color".into(), ".ex.Color".into()),
                (EntryKind::Message, "Person".into(), ".ex.Person".into()),
                (EntryKind::Enum, "Status".into(), ".ex.Person.Status".into()),
            ]
        );
    }

    #[test]
    fn entries_that_compare_equal_stay_in_the_order_of_the_schema() {
        let schema = schema(
            "message A { message Same { } enum Same2 { X = 0; } }\nmessage B { message Same { } }\nenum E { Y = 0; }",
        );
        let always_equal = |_: &str, _: &str| std::cmp::Ordering::Equal;
        let names: Vec<_> = entries(&schema, always_equal)
            .into_iter()
            .map(|entry| entry.full_name)
            .collect();
        // Each message, its nested messages, then its nested enums; top-level enums last.
        assert_eq!(names, [".A", ".A.Same", ".A.Same2", ".B", ".B.Same", ".E"]);
    }

    #[test]
    fn the_order_is_the_callers() {
        let schema = schema(EXAMPLE);
        let reversed = |a: &str, b: &str| b.cmp(a);
        let names: Vec<_> = entries(&schema, reversed)
            .into_iter()
            .map(|entry| entry.name)
            .collect();
        assert_eq!(names, ["Status", "Person", "Color", "Address"]);
    }

    /// The lines of the page's view of a message.
    fn lines(schema: &ProtobufSchemaInfo, name: &str) -> Vec<String> {
        let shown = detail(schema, &entry(schema, name))
            .and_then(Result::ok)
            .unwrap_or_else(|| unreachable!("no detail for {name}"));
        shown.display.lines().map(str::to_owned).collect()
    }

    #[test]
    fn hints_follow_the_field_type_not_the_value_name() {
        let lines = lines(&schema(EXAMPLE), "Person");
        // `UNKNOWN` is a value of both enums, and each field has its own enum's hint.
        assert!(
            lines.contains(&r#"  "status": "UNKNOWN", // ACTIVE | UNKNOWN"#.to_owned()),
            "{lines:#?}"
        );
        assert!(
            lines.contains(&r#"    "color": "UNKNOWN" // RED | UNKNOWN"#.to_owned()),
            "{lines:#?}"
        );
    }

    #[test]
    fn every_element_of_a_repeated_enum_has_the_hint() {
        let lines = lines(&schema(EXAMPLE), "Person");
        assert!(
            lines.contains(&r#"    "UNKNOWN" // RED | UNKNOWN"#.to_owned()),
            "{lines:#?}"
        );
    }

    #[test]
    fn an_uppercase_string_in_a_plain_field_has_no_hint() {
        let lines = lines(&schema(EXAMPLE), "Person");
        assert!(lines.contains(&r#"  "code": "","#.to_owned()), "{lines:#?}");
    }

    #[test]
    fn the_view_is_the_copy_once_the_hints_are_stripped() {
        let schema = schema(EXAMPLE);
        for name in ["Person", "Address"] {
            let shown = detail(&schema, &entry(&schema, name))
                .and_then(Result::ok)
                .unwrap_or_else(|| unreachable!("{name}"));
            let stripped: Vec<_> = shown
                .display
                .lines()
                .map(|line| line.split(" // ").next().unwrap_or(line))
                .collect();
            assert_eq!(stripped.join("\n"), shown.copy, "{name}");
            assert!(shown.display.contains(" // "), "{name}");
        }
    }

    #[test]
    fn an_enum_is_its_name_and_values() {
        let schema = schema(EXAMPLE);
        let shown = detail(&schema, &entry(&schema, "Color"))
            .and_then(Result::ok)
            .unwrap_or_else(|| unreachable!("Color"));
        assert_eq!(
            shown.display,
            "{\n  \"name\": \"Color\",\n  \"values\": {\n    \"RED\": 1,\n    \"UNKNOWN\": 0\n  }\n}"
        );
        assert_eq!(shown.copy, shown.display);
    }

    #[test]
    fn an_entry_the_schema_does_not_have_has_no_detail() {
        let schema = schema(EXAMPLE);
        let gone = |kind| Entry {
            kind,
            name: "Gone".into(),
            full_name: ".ex.Gone".into(),
        };
        assert_eq!(detail(&schema, &gone(EntryKind::Message)), None);
        assert_eq!(detail(&schema, &gone(EntryKind::Enum)), None);
    }

    #[test]
    fn an_entry_is_found_by_its_full_name_not_its_name() {
        let schema = schema(
            "message A { message Item { string inner = 1; } }\nmessage Item { string outer = 1; }",
        );
        let outer = Entry {
            kind: EntryKind::Message,
            name: "Item".into(),
            full_name: ".Item".into(),
        };
        let inner = Entry {
            full_name: ".A.Item".into(),
            ..outer.clone()
        };
        let copy = |entry: &Entry| detail(&schema, entry).and_then(Result::ok).map(|d| d.copy);
        assert_eq!(copy(&outer).as_deref(), Some("{\n  \"outer\": \"\"\n}"));
        assert_eq!(copy(&inner).as_deref(), Some("{\n  \"inner\": \"\"\n}"));
    }

    #[test]
    fn a_source_is_blank_when_javascript_trim_leaves_nothing() {
        for source in [
            "",
            " ",
            "\n\t\r",
            "\u{feff}",
            "\u{a0}\u{3000}\u{2028}\u{2029}\u{b}\u{c}",
            " \u{feff} ",
        ] {
            assert!(is_blank(source), "{source:?}");
        }
        // `trim` does not remove U+0085, nor anything that is not space.
        for source in ["\u{85}", "a", " a ", "\u{200b}", "\u{feff}x", "//"] {
            assert!(!is_blank(source), "{source:?}");
        }
    }
}
