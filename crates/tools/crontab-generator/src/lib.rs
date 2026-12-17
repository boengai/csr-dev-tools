//! Crontab Generator, `main`'s
//! `src/components/feature/time/CrontabGenerator.tsx`: a cron expression built
//! from a choice for each of its five fields, with what it means and when it
//! next runs in UTC. The same choices always give the same expression, so it
//! runs when the dialog opens and on every change, with no Generate button. It
//! saves its choices, and never the output.

mod fields;
mod options;

use std::rc::Rc;

use logic_crontab::{Config, describe, next_runs};
use registry::{StorageKey, ToolKey};
use ui::components::field_list::Field;
use ui::entry::{Generator, ToolEntry, ToolView};
use ui::shells::generator::{FieldsOutput, LiveFieldsProps};

use self::options::draw;

pub static ENTRY: ToolEntry<Generator> = ui::tool_entry!(
    CrontabGenerator,
    extern "crontab_generator" fn CrontabGeneratorEntry() -> ToolView<Generator>
);

/// How many runs `main` lists.
const NEXT_RUN_COUNT: usize = 5;

#[expect(non_snake_case, reason = "ADR-0035 §7 names the entry so")]
fn CrontabGeneratorEntry((): ()) -> ToolView<Generator> {
    ToolView::generator_live_fields(LiveFieldsProps {
        title: ToolKey::CrontabGenerator.tool().name.to_owned(),
        description: Some(ToolKey::CrontabGenerator.tool().description.to_owned()),
        trigger_label: "Build",
        storage_key: StorageKey::CRONTAB_GENERATOR,
        options: draw,
        // A choice cannot be rejected, so there is never an error for the status slot.
        generate: |config| Ok(Rc::from(rows(config, platform::date::now().ok()))),
        output: FieldsOutput {
            label: "Cron expression",
            placeholder: "Pick a mode for each field to build an expression",
        },
    })
}

/// The rows `main` makes: the expression, which copies, then its words, then
/// the runs one to a line, which do not. A saved choice cannot be rejected, so
/// there is no error: an expression cron does not read says so in its words and
/// lists no runs. Where the browser has no clock to say what "next" is (the
/// native tests), the runs row is left out as when there are none.
fn rows(config: &Config, now: Option<i64>) -> Vec<Field> {
    let expression = config.expression();
    let mut rows = vec![
        Field::new("Cron expression", expression.clone()),
        Field::new("Description", describe(&expression)).without_copy(),
    ];
    let runs = now.map_or_else(Vec::new, |now| next_runs(&expression, now, NEXT_RUN_COUNT));
    if !runs.is_empty() {
        let label = format!("Next {} runs (UTC)", runs.len());
        rows.push(Field::new(label, runs.join("\n")).without_copy());
    }
    rows
}

#[cfg(test)]
mod tests;
