//! The schemas that `javascript/cases.mjs` builds from a template: the same
//! text, built again here.

/// `n` messages, each with `fields` fields of the next.
fn chain(n: usize, fields: usize) -> String {
    let each = |i: usize| {
        let names = ["a", "b"].iter().take(fields);
        let fields: Vec<_> = names
            .enumerate()
            .map(|(at, name)| format!("M{} {name} = {};", i + 1, at + 1))
            .collect();
        format!("message M{i} {{ {} }}\n", fields.join(" "))
    };
    let messages = (0..n).map(each).collect::<Vec<String>>().concat();
    format!("{messages}message M{n} {{ int32 x = 1; }}")
}

fn numbered(n: usize, each: impl Fn(usize) -> String, separator: &str) -> String {
    (0..n).map(each).collect::<Vec<_>>().join(separator)
}

pub(super) fn build(template: &str, n: usize) -> String {
    match template {
        "fan" => chain(n, 2),
        "chain" => chain(n, 1),
        "nest" => format!(
            "{}string a = 1;{}",
            "message M { ".repeat(n),
            " }".repeat(n)
        ),
        "wide" => numbered(n, |i| format!("message M{i} {{ string a = 1; }}"), "\n"),
        "fields" => format!(
            "message M {{ {} }}",
            numbered(n, |i| format!("string f{i} = {};", i + 1), " ")
        ),
        "values" => format!(
            "enum E {{ {} }} message M {{ E e = 1; repeated E es = 2; }}",
            numbered(n, |i| format!("V{i} = {i};"), " ")
        ),
        "hints" => format!(
            "enum E {{ {} }} message M {{ {} }}",
            numbered(50, |i| format!("VALUE_NUMBER_{i} = {i};"), " "),
            numbered(n, |i| format!("E f{i} = {};", i + 1), " ")
        ),
        "junk" => format!("{}message", "message M { string a = 1; }\n".repeat(n)),
        other => unreachable!("no template {other}"),
    }
}
