//! Cron Parser, `main`'s `src/components/feature/time/CronExpressionParser.tsx`:
//! a five-field cron expression in words, and the times it next runs in UTC,
//! with a button for each of eight common expressions. It saves its source,
//! as `main` does.

use logic_cron_parser::Schedule;
use registry::{StorageKey, ToolKey};
use ui::components::field_list::Field;
use ui::entry::{ToolEntry, ToolView, Transformer};
use ui::shells::transformer::{Preset, Presets, TransformerShellProps};

pub static ENTRY: ToolEntry<Transformer> = ui::tool_entry!(
    CronExpressionParser,
    extern "cron_expression_parser" fn CronExpressionParserEntry() -> ToolView<Transformer>
);

/// How many runs `main` lists.
const NEXT_RUN_COUNT: usize = 10;

/// `main`'s `CRON_PRESETS`.
const PRESETS: &[Preset] = &[
    Preset {
        label: "Every minute",
        source: "* * * * *",
    },
    Preset {
        label: "Every 5 minutes",
        source: "*/5 * * * *",
    },
    Preset {
        label: "Every hour",
        source: "0 * * * *",
    },
    Preset {
        label: "Daily at midnight",
        source: "0 0 * * *",
    },
    Preset {
        label: "Weekdays at 9 AM",
        source: "0 9 * * 1-5",
    },
    Preset {
        label: "Weekly on Sunday",
        source: "0 0 * * 0",
    },
    Preset {
        label: "Monthly on the 1st",
        source: "0 0 1 * *",
    },
    Preset {
        label: "Daily at 4:30 AM",
        source: "30 4 * * *",
    },
];

#[expect(non_snake_case, reason = "ADR-0035 §7 names the entry so")]
fn CronExpressionParserEntry((): ()) -> ToolView<Transformer> {
    ToolView::transformer_saved_presets(
        TransformerShellProps {
            title: ToolKey::CronExpressionParser.tool().name.to_owned(),
            description: Some(ToolKey::CronExpressionParser.tool().description.to_owned()),
            trigger_label: "Parse",
            source_label: "Cron Expression".to_owned(),
            source_placeholder: "* * * * *".to_owned(),
            result_label: "Schedule".to_owned(),
            result_placeholder: "Enter a cron expression, or pick a preset, to see when it runs"
                .to_owned(),
            compute: |source| schedule(source, platform::date::now().ok()),
        },
        StorageKey::CRON_EXPRESSION_PARSER,
        Presets(PRESETS),
    )
}

/// The rows `main` makes: the description, and the runs one to a line, so that
/// a Copy takes the whole schedule. Where the browser has no clock to say what
/// "next" is (the native tests), there are no runs to list and the row is left
/// out.
fn schedule(source: &str, now: Option<i64>) -> Result<Vec<Field>, String> {
    let schedule = Schedule::parse(source)?;
    let mut rows = vec![Field::new("Description", schedule.description())];
    if let Some(now) = now {
        let runs = schedule.next_runs(now, NEXT_RUN_COUNT);
        rows.push(Field::new(
            format!("Next {} runs (UTC)", runs.len()),
            runs.join("\n"),
        ));
    }
    Ok(rows)
}

#[cfg(test)]
mod tests;
