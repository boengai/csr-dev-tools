//! The modes, the notice and the narration of a failure.

use super::*;

fn convert(key: &str, source: &str) -> Result<Noted, String> {
    (MODES.iter().find(|mode| mode.key == key).unwrap().convert)(source)
}

#[test]
fn env_to_json_is_the_first_mode_as_on_main() {
    let labels: Vec<_> = MODES.iter().map(|mode| (mode.key, mode.label)).collect();
    assert_eq!(
        labels,
        [
            ("env-to-json", ".env → JSON"),
            ("env-to-yaml", ".env → YAML"),
            ("json-to-env", "JSON → .env"),
            ("yaml-to-env", "YAML → .env"),
        ]
    );
}

#[test]
fn each_mode_names_its_panes_and_prompts_as_main_does() {
    let panes: Vec<_> = MODES
        .iter()
        .map(|mode| {
            (
                mode.source_label,
                mode.source_placeholder,
                mode.result_label,
                mode.result_placeholder,
            )
        })
        .collect();
    assert_eq!(
        panes,
        [
            (
                ".env Input",
                "DATABASE_URL=postgres://localhost:5432/mydb\nAPI_KEY=\"sk-abc123\"\n# Comment line",
                "JSON Output",
                "Paste a .env file to convert it to JSON"
            ),
            (
                ".env Input",
                "DATABASE_URL=postgres://localhost:5432/mydb\nAPI_KEY=\"sk-abc123\"",
                "YAML Output",
                "Paste a .env file to convert it to YAML"
            ),
            (
                "JSON Input",
                "{\n  \"DATABASE_URL\": \"postgres://localhost:5432/mydb\"\n}",
                ".env Output",
                "Paste JSON to convert it to .env"
            ),
            (
                "YAML Input",
                "DATABASE_URL: postgres://localhost:5432/mydb\nAPI_KEY: sk-abc123",
                ".env Output",
                "Paste YAML to convert it to .env"
            ),
        ]
    );
}

/// `main` saves a mode's source under `csr-dev-tools-<mode>-source`, and the
/// mode under `csr-dev-tools-env-file-converter-mode`.
#[test]
fn each_mode_saves_its_source_under_its_own_key() {
    let keys: Vec<_> = MODES
        .iter()
        .map(|mode| mode.source_key.map(StorageKey::as_str))
        .collect();
    assert_eq!(
        keys,
        [
            Some("csr-dev-tools-env-to-json-source"),
            Some("csr-dev-tools-env-to-yaml-source"),
            Some("csr-dev-tools-json-to-env-source"),
            Some("csr-dev-tools-yaml-to-env-source"),
        ]
    );
    assert_eq!(
        StorageKey::ENV_FILE_CONVERTER_MODE.as_str(),
        "csr-dev-tools-env-file-converter-mode"
    );
}

#[test]
fn a_env_source_is_json_with_a_notice_for_the_lines_it_could_not_read() {
    let noted = convert("env-to-json", "A=1\nnope\n=x\nB=\"two\"").unwrap();
    assert_eq!(noted.text, "{\n  \"A\": \"1\",\n  \"B\": \"two\"\n}");
    assert_eq!(
        noted.notices,
        ["Line 2: malformed (no = sign); Line 3: empty key"]
    );
}

#[test]
fn a_clean_env_source_has_no_notice() {
    let noted = convert("env-to-json", "A=1\n# c\n\nB=2").unwrap();
    assert_eq!(noted.notices, Vec::<String>::new());
}

#[test]
fn a_env_source_is_yaml_with_the_same_notice() {
    let noted = convert("env-to-yaml", "A=1\nB=x y\nnope").unwrap();
    assert_eq!(noted.text, "A: \"1\"\nB: x y\n");
    assert_eq!(noted.notices, ["Line 3: malformed (no = sign)"]);
    assert_eq!(
        convert("env-to-yaml", "A=1").unwrap().notices,
        Vec::<String>::new()
    );
}

#[test]
fn a_json_object_is_env_text_and_never_has_a_notice() {
    let noted = convert("json-to-env", r#"{"A":"x y","B":2}"#).unwrap();
    assert_eq!(
        (noted.text.as_str(), noted.notices.len()),
        ("A=\"x y\"\nB=2", 0)
    );
}

#[test]
fn a_yaml_mapping_is_env_text_and_never_has_a_notice() {
    let noted = convert("yaml-to-env", "A: x y\nB: 2").unwrap();
    assert_eq!(
        (noted.text.as_str(), noted.notices.len()),
        ("A=\"x y\"\nB=2", 0)
    );
}

#[test]
fn a_source_that_does_not_parse_is_named_for_its_format() {
    assert_eq!(
        convert("json-to-env", "{bad"),
        Err("Invalid JSON: key must be a string at line 1 column 2".to_owned())
    );
    assert_eq!(
        convert("yaml-to-env", "a: [1"),
        Err("Invalid YAML: Expected ',' or ']' in flow sequence".to_owned())
    );
}

#[test]
fn any_other_failure_flows_through_as_it_is() {
    assert_eq!(
        convert("json-to-env", "[1]"),
        Err("Input must be a JSON object".to_owned())
    );
    assert_eq!(
        convert("yaml-to-env", "- 1"),
        Err("Input must be a YAML mapping".to_owned())
    );
    assert!(
        convert("json-to-env", r#"{"a":{}}"#)
            .unwrap_err()
            .starts_with("Value for \"a\" is a nested object/array")
    );
    assert!(
        convert("yaml-to-env", "a:\n  b: 1")
            .unwrap_err()
            .starts_with("Value for \"a\" is a nested object/array")
    );
}

#[test]
fn a_size_error_of_a_valid_mapping_is_kept_and_any_other_is_not_a_mapping() {
    let too_large = "Output is too large (more than 64 MiB)";
    assert_eq!(not_a_mapping(too_large.to_owned()), too_large);
    assert_eq!(
        not_a_mapping("anything else".to_owned()),
        "Input must be a YAML mapping"
    );
}

/// What `main` loses (#747): a multi-line value, a key with `=`, a backslash,
/// and `[1,2]` read back as a list.
#[test]
fn a_env_source_goes_through_json_and_back_as_it_was() {
    let source = "A=\"line1\nline2\"\nB=\"say \\\"hi\\\" C:\\\\dir\"\n\"k=1\"=v\nC='lit\\eral'";
    let json = convert("env-to-json", source).unwrap().text;
    assert_eq!(
        json,
        "{\n  \"A\": \"line1\\nline2\",\n  \"B\": \"say \\\"hi\\\" C:\\\\dir\",\n  \"k=1\": \"v\",\n  \"C\": \"lit\\\\eral\"\n}"
    );
    let env = convert("json-to-env", &json).unwrap().text;
    assert_eq!(
        env,
        "A=\"line1\\nline2\"\nB=\"say \\\"hi\\\" C:\\\\dir\"\n\"k=1\"=v\nC=\"lit\\\\eral\""
    );
    assert_eq!(convert("env-to-json", &env).unwrap().text, json);
}

#[test]
fn a_env_source_goes_through_yaml_and_back_as_it_was() {
    let source = "TAGS=[1,2]\nFLAG=yes\nHEX=0x1F\nMULTI=\"a\nb\"\nPATH_=a\\dir";
    let yaml = convert("env-to-yaml", source).unwrap().text;
    assert_eq!(
        yaml,
        "TAGS: \"[1,2]\"\nFLAG: \"yes\"\nHEX: \"0x1F\"\nMULTI: \"a\\nb\"\nPATH_: a\\dir\n"
    );
    let env = convert("yaml-to-env", &yaml).unwrap().text;
    assert_eq!(
        convert("env-to-json", &env).unwrap().text,
        convert("env-to-json", source).unwrap().text
    );
}

#[test]
fn a_key_with_a_quote_goes_through_yaml_and_back_with_the_entry_after_it() {
    let source = "\"a:\\\"b\"=one\nNEXT=two";
    let yaml = convert("env-to-yaml", source).unwrap().text;
    assert_eq!(yaml, "\"a:\\\"b\": one\nNEXT: two\n");
    let env = convert("yaml-to-env", &yaml).unwrap().text;
    assert_eq!(
        convert("env-to-json", &env).unwrap().text,
        convert("env-to-json", source).unwrap().text
    );
}

#[test]
fn a_quoted_key_is_read_to_its_closing_quote() {
    assert_eq!(
        convert("env-to-json", "\"a=b\"=c").unwrap().text,
        "{\n  \"a=b\": \"c\"\n}"
    );
}

#[test]
fn a_yaml_mapping_with_a_block_scalar_is_one_line_per_entry() {
    assert_eq!(
        convert("yaml-to-env", "a: |\n  line1\n  line2\nb: 1")
            .unwrap()
            .text,
        "a=\"line1\\nline2\\n\"\nb=1"
    );
}
