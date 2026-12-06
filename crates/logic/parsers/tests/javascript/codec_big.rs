//! The inputs that `javascript/codec_cases.mjs` builds from a template: the
//! same text, built again here.

fn varint_hex(value: usize) -> String {
    let mut n = value;
    let mut out = String::new();
    loop {
        let low = u8::try_from(n & 0x7f).unwrap_or_default();
        n >>= 7;
        let byte = if n > 0 { low | 0x80 } else { low };
        out = format!("{out}{byte:02x}");
        if n == 0 {
            return out;
        }
    }
}

fn numbered(n: usize, each: impl Fn(usize) -> String, separator: &str) -> String {
    (0..n).map(each).collect::<Vec<_>>().join(separator)
}

pub(super) fn build(template: &str, n: usize) -> String {
    match template {
        "selfDepthHex" => (0..n).fold("0801".to_owned(), |body, _| {
            format!("0a{}{body}", varint_hex(body.len() / 2))
        }),
        "jsonDepth" => format!("{}{{}}{}", "{\"a\":".repeat(n), "}".repeat(n)),
        "jsonArrayDepth" => format!("{}{}", "[".repeat(n), "]".repeat(n)),
        "bigHex" => format!("0a{}{}", varint_hex(n), "41".repeat(n)),
        "manyFields" => "0801".repeat(n),
        "wideJson" => format!(
            "{{\"tags\": [{}]}}",
            numbered(n, |i| format!("\"t{i}\""), ",")
        ),
        "manyUnknown" => "7805".repeat(n),
        "schemaDepth" => format!("{}int32 a = 1;{}", "message A { ".repeat(n), " }".repeat(n)),
        "schemaMany" => numbered(n, |i| format!("message M{i} {{ int32 a = 1; }}"), "\n"),
        "schemaFields" => format!(
            "message M {{ {} }}",
            numbered(n, |i| format!("int32 f{i} = {};", i + 1), " ")
        ),
        other => unreachable!("no template {other}"),
    }
}
