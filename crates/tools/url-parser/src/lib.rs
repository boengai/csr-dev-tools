//! URL Parser, `main`'s `src/components/feature/encoding/UrlParser.tsx`: a URL
//! broken into its parts, one row each. It saves nothing: a URL can carry a
//! token or a signed parameter.

use logic_url::parse_url;
use registry::ToolKey;
use ui::components::field_list::Field;
use ui::entry::{ToolEntry, ToolView, Transformer};
use ui::shells::transformer::TransformerShellProps;
use ui::text::trim_js;

pub static ENTRY: ToolEntry<Transformer> = ui::tool_entry!(
    UrlParser,
    extern "url_parser" fn UrlParserEntry() -> ToolView<Transformer>
);

#[expect(non_snake_case, reason = "ADR-0035 §7 names the entry so")]
fn UrlParserEntry((): ()) -> ToolView<Transformer> {
    ToolView::transformer(TransformerShellProps {
        title: ToolKey::UrlParser.tool().name.to_owned(),
        description: Some(ToolKey::UrlParser.tool().description.to_owned()),
        trigger_label: "Parse",
        source_label: "URL".to_owned(),
        source_placeholder: "https://example.com:8080/path?key=value#section".to_owned(),
        result_label: "URL parts".to_owned(),
        result_placeholder: "Enter a URL to break it into parts".to_owned(),
        compute: url_parts,
    })
}

/// A row for each part, and one for each query parameter.
fn url_parts(source: &str) -> Result<Vec<Field>, String> {
    let url = parse_url(trim_js(source)).map_err(|invalid| invalid.to_string())?;
    let mut fields = vec![
        Field::new("Protocol", url.protocol),
        Field::new("Hostname", url.hostname),
        part("Port", url.port, "default"),
        Field::new("Path", url.pathname),
        part("Hash", url.hash, "(none)"),
        part("Query String", url.search, "(none)"),
    ];
    fields.extend(
        url.search_params
            .into_iter()
            .map(|param| Field::new(format!("Query: {}", param.key), param.value)),
    );
    Ok(fields)
}

/// A part the URL leaves out reads as `missing`, with nothing to copy.
fn part(label: &str, value: String, missing: &str) -> Field {
    if value.is_empty() {
        Field::new(label, missing).without_copy()
    } else {
        Field::new(label, value)
    }
}

#[cfg(test)]
mod tests;
