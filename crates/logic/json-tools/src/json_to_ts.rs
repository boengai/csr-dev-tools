//! TypeScript types inferred from one JSON value.

use serde_json::Value;
use std::collections::HashSet;

pub struct JsonToTsOptions {
    pub optional_properties: bool,
    pub root_name: String,
    pub use_interface: bool,
}

impl Default for JsonToTsOptions {
    fn default() -> Self {
        Self {
            optional_properties: false,
            root_name: "Root".into(),
            use_interface: true,
        }
    }
}

struct Collector {
    types: Vec<(String, String)>, // (name, body)
    built: HashSet<String>,
}

impl Collector {
    fn new() -> Self {
        Self {
            types: Vec::new(),
            built: HashSet::new(),
        }
    }
}

pub fn json_to_typescript(json: &str, options: &JsonToTsOptions) -> Result<String, String> {
    let parsed: Value = serde_json::from_str(json).map_err(|e| e.to_string())?;
    let mut collector = Collector::new();

    let Some(root) = parsed.as_object() else {
        let t = infer_type(&parsed, &options.root_name, &mut collector);
        return Ok(if options.use_interface {
            format!("interface {} {{\n  value: {}\n}}", options.root_name, t)
        } else {
            format!("type {} = {{\n  value: {}\n}}", options.root_name, t)
        });
    };

    build_object_type(root, &options.root_name, &mut collector);

    let output: Vec<String> = collector
        .types
        .iter()
        .rev()
        .map(|(name, body)| {
            if body == "Record<string, unknown>" {
                if options.use_interface {
                    format!("interface {name} extends Record<string, unknown> {{}}")
                } else {
                    format!("type {name} = Record<string, unknown>")
                }
            } else {
                let formatted = if options.optional_properties {
                    body.lines()
                        .map(|line| {
                            // Replace "  key: type" with "  key?: type"
                            if line.starts_with("  ") && line.contains(": ") {
                                line.replacen(": ", "?: ", 1)
                            } else {
                                line.to_string()
                            }
                        })
                        .collect::<Vec<_>>()
                        .join("\n")
                } else {
                    body.clone()
                };
                if options.use_interface {
                    format!("interface {name} {{\n{formatted}\n}}")
                } else {
                    format!("type {name} = {{\n{formatted}\n}}")
                }
            }
        })
        .collect();

    Ok(output.join("\n\n"))
}

fn infer_type(value: &Value, key: &str, collector: &mut Collector) -> String {
    match value {
        Value::Null => "null".into(),
        Value::Bool(_) => "boolean".into(),
        Value::Number(_) => "number".into(),
        Value::String(_) => "string".into(),
        Value::Array(arr) => infer_array_type(arr, key, collector),
        Value::Object(map) => {
            let type_name = to_pascal_case(key);
            build_object_type(map, &type_name, collector);
            type_name
        }
    }
}

fn infer_array_type(arr: &[Value], key: &str, collector: &mut Collector) -> String {
    if arr.is_empty() {
        return "Array<unknown>".into();
    }

    let singular = key
        .strip_suffix('s')
        .filter(|stem| !stem.is_empty())
        .unwrap_or(key);

    let mut types = Vec::new();
    let mut seen = HashSet::new();
    for item in arr {
        let t = infer_type(item, singular, collector);
        if seen.insert(t.clone()) {
            types.push(t);
        }
    }

    let inner = if types.len() == 1 {
        types[0].clone()
    } else {
        types.join(" | ")
    };

    format!("Array<{inner}>")
}

fn build_object_type(obj: &serde_json::Map<String, Value>, name: &str, collector: &mut Collector) {
    if collector.built.contains(name) {
        return;
    }
    collector.built.insert(name.to_string());

    if obj.is_empty() {
        collector
            .types
            .push((name.to_string(), "Record<string, unknown>".to_string()));
        return;
    }

    let mut lines = Vec::new();
    for (k, v) in obj {
        let ts_type = infer_type(v, k, collector);
        lines.push(format!("  {k}: {ts_type}"));
    }

    collector.types.push((name.to_string(), lines.join("\n")));
}

fn to_pascal_case(s: &str) -> String {
    let mut result = String::new();
    let mut capitalize_next = true;

    for ch in s.chars() {
        if !ch.is_ascii_alphanumeric() {
            capitalize_next = true;
        } else if capitalize_next {
            result.extend(ch.to_uppercase());
            capitalize_next = false;
        } else {
            result.push(ch);
        }
    }

    if result.starts_with(|c: char| c.is_ascii_digit()) {
        result.insert(0, '_');
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    fn convert(json: &str) -> String {
        json_to_typescript(json, &JsonToTsOptions::default()).unwrap()
    }

    fn type_alias() -> JsonToTsOptions {
        JsonToTsOptions {
            use_interface: false,
            ..Default::default()
        }
    }

    fn optional() -> JsonToTsOptions {
        JsonToTsOptions {
            optional_properties: true,
            ..Default::default()
        }
    }

    #[test]
    fn basic_object() {
        assert_eq!(
            convert(r#"{"name":"John","age":30,"active":true}"#),
            "interface Root {\n  name: string\n  age: number\n  active: boolean\n}"
        );
    }

    #[test]
    fn nested_objects() {
        assert_eq!(
            convert(r#"{"user":{"name":"John","address":{"city":"NYC"}},"meta":{"id":1}}"#),
            "interface Root {\n  user: User\n  meta: Meta\n}\n\n\
             interface Meta {\n  id: number\n}\n\n\
             interface User {\n  name: string\n  address: Address\n}\n\n\
             interface Address {\n  city: string\n}"
        );
    }

    #[test]
    fn the_first_object_to_take_a_name_defines_it() {
        assert_eq!(
            convert(r#"{"a":{"item":{"x":1}},"b":{"item":{"y":"s"}}}"#),
            "interface Root {\n  a: A\n  b: B\n}\n\n\
             interface B {\n  item: Item\n}\n\n\
             interface A {\n  item: Item\n}\n\n\
             interface Item {\n  x: number\n}"
        );
    }

    #[test]
    fn use_type_alias() {
        assert_eq!(
            json_to_typescript(r#"{"user":{"name":"John"}}"#, &type_alias()).unwrap(),
            "type Root = {\n  user: User\n}\n\ntype User = {\n  name: string\n}"
        );
    }

    #[test]
    fn optional_properties() {
        assert_eq!(
            json_to_typescript(r#"{"name":"John","tags":[{"id":1}]}"#, &optional()).unwrap(),
            "interface Root {\n  name?: string\n  tags?: Array<Tag>\n}\n\n\
             interface Tag {\n  id?: number\n}"
        );
    }

    #[test]
    fn optional_marks_the_first_colon_of_an_indented_line() {
        assert_eq!(
            json_to_typescript(r#"{"a: b":1}"#, &optional()).unwrap(),
            "interface Root {\n  a?: b: number\n}"
        );
        // A key with a line break leaves a line without the indent, which is
        // left as it is.
        assert_eq!(
            json_to_typescript(r#"{"a: b\nc":1}"#, &optional()).unwrap(),
            "interface Root {\n  a?: b\nc: number\n}"
        );
    }

    #[test]
    fn custom_root_name() {
        let options = JsonToTsOptions {
            root_name: "ApiResponse".into(),
            ..Default::default()
        };
        assert_eq!(
            json_to_typescript(r#"{"id":1}"#, &options).unwrap(),
            "interface ApiResponse {\n  id: number\n}"
        );
    }

    #[test]
    fn keys_keep_their_order() {
        assert_eq!(
            convert(r#"{"z":1,"a":2}"#),
            "interface Root {\n  z: number\n  a: number\n}"
        );
    }

    #[test]
    fn empty_object() {
        assert_eq!(
            convert(r#"{"meta":{}}"#),
            "interface Root {\n  meta: Meta\n}\n\n\
             interface Meta extends Record<string, unknown> {}"
        );
        assert_eq!(
            json_to_typescript("{}", &type_alias()).unwrap(),
            "type Root = Record<string, unknown>"
        );
    }

    #[test]
    fn empty_array() {
        assert_eq!(
            convert(r#"{"items":[]}"#),
            "interface Root {\n  items: Array<unknown>\n}"
        );
    }

    #[test]
    fn null_value() {
        assert_eq!(
            convert(r#"{"value":null}"#),
            "interface Root {\n  value: null\n}"
        );
    }

    #[test]
    fn arrays_list_each_type_once() {
        assert_eq!(
            convert(r#"{"data":[1,"hello",2,true,null],"grid":[[1],[2]]}"#),
            "interface Root {\n  data: Array<number | string | boolean | null>\n  \
             grid: Array<Array<number>>\n}"
        );
    }

    #[test]
    fn array_items_take_the_key_without_its_final_s() {
        assert_eq!(
            convert(r#"{"items":[{"id":1},{"id":2}],"data":[{}],"s":[{"a":1}],"as":[{"b":1}]}"#),
            "interface Root {\n  items: Array<Item>\n  data: Array<Data>\n  s: Array<S>\n  \
             as: Array<A>\n}\n\n\
             interface A {\n  b: number\n}\n\n\
             interface S {\n  a: number\n}\n\n\
             interface Data extends Record<string, unknown> {}\n\n\
             interface Item {\n  id: number\n}"
        );
    }

    #[test]
    fn type_names_are_pascal_case() {
        assert_eq!(
            convert(r#"{"user_home-page v2":{"a":1},"2fa":{"b":1}}"#),
            "interface Root {\n  user_home-page v2: UserHomePageV2\n  2fa: _2fa\n}\n\n\
             interface _2fa {\n  b: number\n}\n\n\
             interface UserHomePageV2 {\n  a: number\n}"
        );
    }

    #[test]
    fn a_root_that_is_not_an_object_is_wrapped_in_value() {
        assert_eq!(
            convert(r#"[1,"a"]"#),
            "interface Root {\n  value: Array<number | string>\n}"
        );
        assert_eq!(
            json_to_typescript(r#""a""#, &type_alias()).unwrap(),
            "type Root = {\n  value: string\n}"
        );
    }

    // As on main: the types an array root collects are not printed.
    #[test]
    fn a_root_array_of_objects_prints_no_item_type() {
        assert_eq!(
            convert(r#"[{"id":1}]"#),
            "interface Root {\n  value: Array<Root>\n}"
        );
    }

    #[test]
    fn invalid_json_reports_the_parse_error() {
        assert_eq!(
            json_to_typescript("{invalid}", &JsonToTsOptions::default()).unwrap_err(),
            "key must be a string at line 1 column 2"
        );
    }
}
