//! Timezone Converter, `main`'s
//! `src/components/feature/time/TimezoneConverter.tsx`: a date and time read in
//! a source zone, and shown in each target zone. The zones, their names and
//! their offsets are the browser's `Intl` data (ADR-0033 §5), asked through the
//! platform layer. It saves its source and its zones, and apart from them the
//! zones a person starred, as `main` does.

mod browser;
mod fields;

use logic_timezone_converter::{build_index, city_of, initial_targets, matches, zone_list};
use registry::{StorageKey, ToolKey};
use ui::components::field_list::Field;
use ui::components::search_picker::Matches;
use ui::entry::{ToolEntry, ToolView, Transformer};
use ui::shells::transformer::{Chosen, SourceButton, TransformerZonesShellProps, Zone, Zones};
use ui::text::trim_js;

use self::browser::Browser;
use self::fields::Fields;

pub static ENTRY: ToolEntry<Transformer> = ui::tool_entry!(
    TimezoneConverter,
    extern "timezone_converter" fn TimezoneConverterEntry() -> ToolView<Transformer>
);

#[expect(non_snake_case, reason = "ADR-0035 §7 names the entry so")]
fn TimezoneConverterEntry((): ()) -> ToolView<Transformer> {
    ToolView::transformer_zones_saved::<Fields>(
        TransformerZonesShellProps {
            title: ToolKey::TimezoneConverter.tool().name.to_owned(),
            description: Some(ToolKey::TimezoneConverter.tool().description.to_owned()),
            trigger_label: "Convert",
            source_label: "Date and time".to_owned(),
            source_placeholder: "2026-11-10 14:30".to_owned(),
            result_placeholder:
                "Enter a date and time (or press Now) to see it in each target timezone".to_owned(),
            zones: Zones {
                source_label: "Source timezone",
                source_placeholder: "Search timezones...",
                targets_label: "Target timezones",
                add_label: "+ Add Timezone",
                add_name: "Add target timezone",
                add_search_label: "Search timezones to add",
                add_search_placeholder: "Search to add timezone...",
                empty: "No timezones found",
                result_label: "Converted times",
                now: SourceButton {
                    label: "Now",
                    source: browser::now,
                },
                favorites: StorageKey::TIMEZONE_FAVORITES,
                list,
                matches: Matches(find),
                initial,
                city_of,
            },
            compute: |source, chosen| rows(source, chosen, &Browser),
        },
        StorageKey::TIMEZONE_CONVERTER,
    )
}

/// The zones the browser knows, as the pickers list them.
fn list() -> Vec<Zone> {
    let supported = platform::intl::supported_time_zones().unwrap_or_default();
    let now = platform::date::now().unwrap_or_default();
    build_index(zone_list(supported), now, &Browser)
        .into_iter()
        .map(|entry| Zone {
            detail: format!("— {}, {}", entry.abbreviation, entry.offset),
            summary: format!("{} ({})", entry.city, entry.abbreviation),
            id: entry.id,
            city: entry.city,
            tokens: entry.search_tokens,
        })
        .collect()
}

/// Whether a query finds a zone with these tokens. `main` trims the query first.
fn find(query: &str, tokens: &[String]) -> bool {
    matches(trim_js(query), tokens)
}

/// The page's own zone, and the zones the Tool opens converting to.
fn initial() -> (String, Vec<String>) {
    let local = browser::local_zone();
    let targets = initial_targets(&local);
    (local, targets)
}

/// The rows `main`'s `computeConversion` makes, each with a Copy. The source
/// is trimmed first, as `main` trims it.
fn rows(
    source: &str,
    chosen: &str,
    zones: &impl logic_timezone_converter::Zones,
) -> Result<Vec<Field>, String> {
    let chosen = Chosen::of(chosen);
    let targets: Vec<&str> = chosen.targets().collect();
    let rows =
        logic_timezone_converter::compute(trim_js(source), chosen.source(), &targets, zones)?;
    Ok(rows
        .into_iter()
        .map(|row| Field::new(row.label, row.value))
        .collect())
}

#[cfg(test)]
mod tests;
