//! Whole outputs taken from develop's `csv` wasm build before the split, so the
//! move and the later edits are held to the same text.

use logic_csv::{csv_to_json, json_to_csv, validate_csv};

const TABLE_JSON: &str = "[{\"name\":\"Smith, Jr.\",\"user\":{\"z\":null,\"a\":[1,\"x\\n\\\"y\\\"\",{\"k\":true,\"b\":false},null,1.5,\"é🎉\\u0001\u{7f}/\"]},\"q\\\"k\":\"say \\\"hi\\\"\"},{\"cr\\r\":\"a\\rb\",\"nl\":\"l1\\nl2\",\"name\":\"日本語\",\"n\":-1.25e-9,\"empty\":{},\"list\":[]}]";
const NUMBERS_JSON: &str = "[{\"n\":-0},{\"n\":1e2},{\"n\":18446744073709551615},{\"n\":18446744073709551616},{\"n\":1.50},{\"n\":[1E+2,-0.0]}]";
const CSV_DOCUMENT: &str = "id,name,code,note\r\n1,\"Doe, J\",2,\"say \"\"hi\"\"\"\n3,é🎉\n\n4,a\"b,5,\"line1\r\nline2\",extra\r\n5,x\ry,\t,\u{1}\\\n";

#[test]
fn json_to_csv_writes_the_same_table() {
    assert_eq!(
        json_to_csv(TABLE_JSON).unwrap(),
        "\"cr\r\",list,n,name,nl,\"q\"\"k\",user.a,user.z\n,,,\"Smith, Jr.\",,\"say \"\"hi\"\"\",\"[1,\"\"x\\n\\\"\"y\\\"\"\"\",{\"\"k\"\":true,\"\"b\"\":false},null,1.5,\"\"é🎉\\u0001\u{7f}/\"\"]\",null\n\"a\rb\",[],-1.25e-9,日本語,\"l1\nl2\",,,"
    );
}

#[test]
fn json_to_csv_writes_numbers_the_same_way() {
    assert_eq!(
        json_to_csv(NUMBERS_JSON).unwrap(),
        "n\n-0.0\n100.0\n18446744073709551615\n1.8446744073709552e+19\n1.5\n\"[100.0,-0.0]\""
    );
}

#[test]
fn csv_to_json_reads_the_same_document_with_indent_0() {
    assert_eq!(
        csv_to_json(CSV_DOCUMENT, 0).unwrap(),
        "[\n{\n\"id\": \"1\",\n\"name\": \"Doe, J\",\n\"code\": \"2\",\n\"note\": \"say \\\"hi\\\"\"\n},\n{\n\"id\": \"3\",\n\"name\": \"é🎉\",\n\"code\": \"\",\n\"note\": \"\"\n},\n{\n\"id\": \"\",\n\"name\": \"\",\n\"code\": \"\",\n\"note\": \"\"\n},\n{\n\"id\": \"4\",\n\"name\": \"a\\\"b\",\n\"code\": \"5\",\n\"note\": \"line1\\r\\nline2\"\n},\n{\n\"id\": \"5\",\n\"name\": \"x\\ry\",\n\"code\": \"\\t\",\n\"note\": \"\\u0001\\\\\"\n}\n]"
    );
}

#[test]
fn csv_to_json_reads_the_same_document_with_indent_2() {
    assert_eq!(
        csv_to_json(CSV_DOCUMENT, 2).unwrap(),
        "[\n  {\n    \"id\": \"1\",\n    \"name\": \"Doe, J\",\n    \"code\": \"2\",\n    \"note\": \"say \\\"hi\\\"\"\n  },\n  {\n    \"id\": \"3\",\n    \"name\": \"é🎉\",\n    \"code\": \"\",\n    \"note\": \"\"\n  },\n  {\n    \"id\": \"\",\n    \"name\": \"\",\n    \"code\": \"\",\n    \"note\": \"\"\n  },\n  {\n    \"id\": \"4\",\n    \"name\": \"a\\\"b\",\n    \"code\": \"5\",\n    \"note\": \"line1\\r\\nline2\"\n  },\n  {\n    \"id\": \"5\",\n    \"name\": \"x\\ry\",\n    \"code\": \"\\t\",\n    \"note\": \"\\u0001\\\\\"\n  }\n]"
    );
}

#[test]
fn csv_to_json_reads_the_same_document_with_indent_4() {
    assert_eq!(
        csv_to_json(CSV_DOCUMENT, 4).unwrap(),
        "[\n    {\n        \"id\": \"1\",\n        \"name\": \"Doe, J\",\n        \"code\": \"2\",\n        \"note\": \"say \\\"hi\\\"\"\n    },\n    {\n        \"id\": \"3\",\n        \"name\": \"é🎉\",\n        \"code\": \"\",\n        \"note\": \"\"\n    },\n    {\n        \"id\": \"\",\n        \"name\": \"\",\n        \"code\": \"\",\n        \"note\": \"\"\n    },\n    {\n        \"id\": \"4\",\n        \"name\": \"a\\\"b\",\n        \"code\": \"5\",\n        \"note\": \"line1\\r\\nline2\"\n    },\n    {\n        \"id\": \"5\",\n        \"name\": \"x\\ry\",\n        \"code\": \"\\t\",\n        \"note\": \"\\u0001\\\\\"\n    }\n]"
    );
}

#[test]
fn the_same_document_is_valid() {
    assert_eq!(validate_csv(CSV_DOCUMENT), None);
}

#[test]
fn a_document_that_repeats_a_header_is_refused() {
    assert_eq!(
        csv_to_json("id,name,id\n1,a,2", 2).unwrap_err(),
        "Duplicate CSV header \"id\": columns with the same name cannot all be kept. Rename one of them."
    );
}
