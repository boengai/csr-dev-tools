//! User Agent Parser, `main`'s `src/components/feature/data/UserAgentParser.tsx`:
//! the browser, OS, device and engine of a user agent string, one row each. It
//! saves its source, as `main` does, and has a "Use my UA" button.

use logic_user_agent_parser::{Named, parse_user_agent};
use registry::{StorageKey, ToolKey};
use ui::components::field_list::Field;
use ui::entry::{ToolEntry, ToolView, Transformer};
use ui::shells::transformer::{SourceButton, TransformerShellProps};

pub static ENTRY: ToolEntry<Transformer> = ui::tool_entry!(
    UserAgentParser,
    extern "user_agent_parser" fn UserAgentParserEntry() -> ToolView<Transformer>
);

#[expect(non_snake_case, reason = "ADR-0035 §7 names the entry so")]
fn UserAgentParserEntry((): ()) -> ToolView<Transformer> {
    ToolView::transformer_saved_source_button(
        TransformerShellProps {
            title: ToolKey::UserAgentParser.tool().name.to_owned(),
            description: Some(ToolKey::UserAgentParser.tool().description.to_owned()),
            trigger_label: "Parse",
            source_label: "User Agent String".to_owned(),
            source_placeholder: "Mozilla/5.0 (Windows NT 10.0; Win64; x64) ...".to_owned(),
            result_label: "Parsed".to_owned(),
            result_placeholder: "Paste a user agent string, or use yours, to parse it".to_owned(),
            compute: |source| Ok(parsed(source)),
        },
        StorageKey::USER_AGENT_PARSER,
        SourceButton {
            label: "Use my UA",
            source: browser_user_agent,
        },
    )
}

/// The browser's own user agent. Where there is no browser, or it will not say,
/// the source stays as it is, as `main` leaves it without a `navigator`.
fn browser_user_agent() -> Option<String> {
    platform::navigator::user_agent().ok()
}

/// `name version`, or `name` when there is no version.
fn named(part: &Named) -> String {
    if part.version.is_empty() {
        part.name.to_owned()
    } else {
        format!("{} {}", part.name, part.version)
    }
}

/// A row per part, in the order `main` lists them. `main` reads a part it
/// cannot find as `—` with nothing to copy, but the parser always names a part
/// (`Unknown` at the least), so no row is ever empty.
fn parsed(source: &str) -> Vec<Field> {
    let agent = parse_user_agent(source);
    vec![
        Field::new("Browser", named(&agent.browser)),
        Field::new("OS", named(&agent.os)),
        Field::new("Device", agent.device),
        Field::new("Engine", named(&agent.engine)),
    ]
}

#[cfg(test)]
mod tests;
