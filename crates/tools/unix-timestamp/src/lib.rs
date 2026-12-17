//! Unix Timestamp, `main`'s `src/components/feature/time/TimeUnixTimestamp.tsx`:
//! a timestamp in seconds or milliseconds as dates, and a Date field, a Time
//! field and a Now button that write a timestamp into the source. It saves
//! nothing, as `main` does not.

use logic_unix_timestamp::{Local, Zone};
use platform::date::LocalTime;
use registry::ToolKey;
use ui::components::field_list::Field;
use ui::components::text_field::FieldType;
use ui::entry::{ToolEntry, ToolView, Transformer};
use ui::shells::transformer::{Picker, Pickers, SourceButton, TransformerShellProps};
use ui::text::trim_js;

pub static ENTRY: ToolEntry<Transformer> = ui::tool_entry!(
    UnixTimestamp,
    extern "unix_timestamp" fn UnixTimestampEntry() -> ToolView<Transformer>
);

#[expect(non_snake_case, reason = "ADR-0035 §7 names the entry so")]
pub fn UnixTimestampEntry((): ()) -> ToolView<Transformer> {
    ToolView::transformer_pickers(
        TransformerShellProps {
            title: ToolKey::UnixTimestamp.tool().name.to_owned(),
            description: Some(ToolKey::UnixTimestamp.tool().description.to_owned()),
            trigger_label: "Convert",
            source_label: "Unix Timestamp".to_owned(),
            source_placeholder: "1700000000 (seconds or milliseconds)".to_owned(),
            result_label: "Dates".to_owned(),
            result_placeholder:
                "Enter a Unix timestamp, or pick a date and time above, to convert it".to_owned(),
            compute: |source| dates(source, &Browser),
        },
        Pickers {
            date: Picker {
                label: "Date (local)",
                name: "unix-date",
                field_type: FieldType::Date,
                show: |source| date_shown(source, &Browser),
                write: |source, date| pick_date(source, date, &Browser),
            },
            time: Picker {
                label: "Time (local)",
                name: "unix-time",
                field_type: FieldType::Time,
                show: |source| time_shown(source, &Browser),
                write: |source, time| pick_time(source, time, &Browser),
            },
            now: SourceButton {
                label: "Now",
                source: now,
            },
        },
    )
}

/// The browser's time zone and clock. Where there is none (the native tests) it
/// answers nothing, and the Tool shows what it can without it.
struct Browser;

impl Zone for Browser {
    fn local(&self, ms: i64) -> Option<Local> {
        let time = platform::date::local_time(ms).ok()??;
        Some(Local {
            year: time.year,
            month: time.month,
            day: time.day,
            hour: time.hour,
            minute: time.minute,
            second: time.second,
        })
    }

    fn to_ms(&self, local: Local) -> Option<i64> {
        platform::date::local_to_ms(LocalTime {
            year: local.year,
            month: local.month,
            day: local.day,
            hour: local.hour,
            minute: local.minute,
            second: local.second,
        })
        .ok()?
    }

    fn now(&self) -> Option<i64> {
        platform::date::now().ok()
    }

    fn local_string(&self, ms: i64) -> Option<String> {
        platform::date::local_string(ms).ok()
    }
}

/// The fields over a source, which `main` trims before it reads it.
fn date_shown(source: &str, zone: &impl Zone) -> String {
    logic_unix_timestamp::date_shown(trim_js(source), zone)
}

fn time_shown(source: &str, zone: &impl Zone) -> String {
    logic_unix_timestamp::time_shown(trim_js(source), zone)
}

fn pick_date(source: &str, date: &str, zone: &impl Zone) -> Option<String> {
    logic_unix_timestamp::pick_date(trim_js(source), date, zone)
}

fn pick_time(source: &str, time: &str, zone: &impl Zone) -> Option<String> {
    logic_unix_timestamp::pick_time(trim_js(source), time, zone)
}

/// The current time in seconds, which Now writes into the source. There is none
/// where there is no clock, and the source stays as it is.
fn now() -> Option<String> {
    logic_unix_timestamp::now_seconds(&Browser)
}

/// The rows `main`'s `computeDates` makes, each with a Copy but the unit.
fn dates(source: &str, zone: &impl Zone) -> Result<Vec<Field>, String> {
    let rows = logic_unix_timestamp::dates(trim_js(source), zone).map_err(str::to_owned)?;
    Ok(rows
        .into_iter()
        .map(|row| {
            let field = Field::new(row.label, row.value);
            if row.copy {
                field
            } else {
                field.without_copy()
            }
        })
        .collect())
}

#[cfg(test)]
mod tests;
