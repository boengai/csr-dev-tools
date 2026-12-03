//! The schemas too big to keep in the corpus, built again: `TEMPLATES` of
//! `corpus.mjs`.

fn repeat(text: &str, n: usize) -> String {
    text.repeat(n)
}

fn join(n: usize, each: impl Fn(usize) -> String, separator: &str) -> String {
    (0..n).map(each).collect::<Vec<_>>().join(separator)
}

fn generated(types: usize, tag: &str) -> String {
    let mut lines = vec!["type Query { a: Int }".to_owned()];
    for i in 0..types {
        let name = format!("T{tag}{i}");
        lines.push(match i % 6 {
            0 => {
                let implements = if i + 2 < types { format!(" implements T{tag}{}", i + 2) } else { String::new() };
                format!("\"\"\"Type {i}\"\"\"\ntype {name}{implements} {{ id: ID!, f{i}(x: Int = {i}, y: [String!] = [\"a\", \"b\"]): [{name}!]! @deprecated(reason: \"r{i}\") }}")
            }
            1 => format!("enum {name} {{ A{i} B{i} @deprecated C{i} }}"),
            2 => format!("interface {name} {{ id: ID! }}"),
            3 => format!("union {name} = T{tag}{} | Query", i.saturating_sub(3)),
            4 => format!("input {name} {{ a: Int = {i}, b: [{name}] }}"),
            _ => format!("scalar {name}\nextend type Query {{ q{i}(a: {name}): {name} }}"),
        });
    }
    lines.join("\n")
}

pub(crate) fn build(template: &str, n: usize) -> String {
    match template {
        "deepFragments" => format!(
            "query {{ {}a{} }} type Query {{ a: Int }}",
            repeat("... on Query { ", n),
            repeat(" }", n)
        ),
        "deepList" => format!(
            "type A {{ a(x: [Int] = {}1{}): Int }}",
            repeat("[", n),
            repeat("]", n)
        ),
        "deepObject" => format!(
            "input I {{ a: Int }} type A {{ a(x: I = {}1{}): Int }}",
            repeat("{a: ", n),
            repeat("}", n)
        ),
        "deepSelection" => format!("query {{ {}b{} }}", repeat("a { ", n), repeat(" }", n)),
        "deepType" => format!("type A {{ a: {}Int{} }}", repeat("[", n), repeat("]", n)),
        "longDescription" => format!("type A {{ \"{}\" a: Int }}", repeat("x", n)),
        "longList" => format!(
            "type A {{ a(x: [Int] = [{}]): Int }}",
            join(n, |i| i.to_string(), ", ")
        ),
        "manyArgs" => format!(
            "type A {{ a({}): Int }}",
            join(n, |i| format!("x{i}: Int = {i}"), ", ")
        ),
        "manyDirectiveArgs" => format!(
            "directive @d({}) on OBJECT\ntype A @d({}) {{ a: Int }}",
            join(n, |i| format!("a{i}: Int"), ", "),
            join(n, |i| format!("a{i}: {i}"), ", ")
        ),
        "manyDirectives" => format!(
            "directive @d repeatable on OBJECT\ntype A {}{{ a: Int }}",
            repeat("@d ", n)
        ),
        "manyEnumValues" => format!("enum E {{ {} }}", join(n, |i| format!("V{i}"), " ")),
        "manyExtensions" => format!(
            "type A {{ a: Int }}\n{}",
            join(n, |i| format!("extend type A {{ e{i}: Int }}"), "\n")
        ),
        "manyFields" => format!("type A {{ {} }}", join(n, |i| format!("f{i}: Int"), " ")),
        "manyTypes" => generated(n, "d"),
        other => panic!("no template {other}"),
    }
}
