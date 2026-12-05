//! The queue step: the files, a live preview of one, and Process
//! (`docs/ux/file-processor.md`).

use dioxus::prelude::*;
use platform::file::FileRef;

use super::compare::{Pane, compare, original_pane, thumb};
use super::file::Item;
use super::format::{count, details, dimensions, file_size};
use super::state::BatchRun;
use super::{ActionIcon, BatchProps, Controls};
use crate::components::icons::{ImageIcon, XIcon};
use crate::shells::file_processor::upload::Picker;
use crate::shells::file_processor::work::{Panes, panes};
use crate::shells::generator::action::ModEnterAction;

/// The list of files: a row across on a phone, a column from tablet width.
pub(super) const ROW_LIST: &str = "flex gap-2 overflow-x-auto p-1 tablet:min-h-0 tablet:grow tablet:flex-col tablet:overflow-x-hidden tablet:overflow-y-auto";

/// How a file says what it is: its size in pixels, then its size in bytes.
fn row_details(item: &Item) -> String {
    details([
        dimensions(item.width(), item.height()),
        Some(file_size(item.size)),
    ])
}

/// A file: a button that previews it, and one that takes it out.
fn row<C: Controls>(item: &Item, selected: bool, run: BatchRun<C>) -> Element {
    let id = item.id;
    let name = &item.name;
    rsx! {
        li { key: "{id}", class: "relative w-56 shrink-0 tablet:w-full",
            button {
                class: "flex w-full items-center gap-2 rounded-sm border p-1 pr-7 text-left transition-colors",
                class: if selected { "border-primary bg-gray-900" } else { "border-gray-800 hover:bg-gray-900" },
                "aria-label": "Preview {name}",
                "aria-pressed": "{selected}",
                r#type: "button",
                onclick: move |_| run.select(id),
                {thumb(item.url(), name)}
                span { class: "flex min-w-0 grow flex-col",
                    span { class: "truncate text-body-sm text-gray-300", "{name}" }
                    span { class: "truncate text-body-xs text-gray-500", "{row_details(item)}" }
                }
            }
            button {
                class: "absolute top-1 right-1 rounded-full p-1 text-gray-400 transition-colors hover:bg-error hover:text-white",
                "aria-label": "Remove {name}",
                r#type: "button",
                onclick: move |_| run.remove(id),
                XIcon { size: 12 }
            }
        }
    }
}

/// The original of the file previewed, and what the Tool makes of it now.
fn live_preview<C: Controls>(tool: &BatchProps<C>, run: BatchRun<C>, item: &Item) -> Element {
    let ready = run.ready();
    let preview = run.s().preview;
    let (made, pending) = (preview.made.cloned(), *preview.pending.read());
    let failed = preview.error.read().is_some();
    let shown = made.as_deref().filter(|_| ready && !failed);
    let result = Pane {
        caption: if pending && ready {
            format!("{} · updating…", tool.result_label)
        } else {
            tool.result_label.to_owned()
        },
        url: shown.and_then(|made| made.url()),
        stale: pending,
        status: (!ready).then_some("Choose the options above to see a preview."),
        details: shown.map(|made| {
            let output = made.output();
            details([
                dimensions(output.width, output.height),
                Some(file_size(output.bytes.len() as u64)),
            ])
        }),
    };
    compare("Live preview", pending, &original_pane(item), &result)
}

fn process_button<C: Controls>(tool: &BatchProps<C>, run: BatchRun<C>, items: usize) -> Element {
    let label = if items > 1 {
        format!("{} {}", tool.action_label, count(items, tool.noun))
    } else {
        tool.action_label.to_owned()
    };
    let icon = match tool.action_icon {
        ActionIcon::Image => rsx! {
            ImageIcon {}
        },
    };
    rsx! {
        // Mounted only in this step, so ⌘/Ctrl+Enter cannot start a second run
        // mid-run.
        ModEnterAction {
            label,
            disabled: !run.ready(),
            icon,
            on_trigger: move |()| run.process_all(),
        }
    }
}

/// The queue: its count, the files, "Add more", and Process under them, beside
/// the preview.
pub(super) fn queue<C: Controls>(
    tool: &BatchProps<C>,
    run: BatchRun<C>,
    add: Callback<Vec<FileRef>>,
) -> Element {
    let items = run.items();
    let previewed = run.previewed();
    let noun = tool.noun;
    let listing = rsx! {
        p { class: "shrink-0 text-body-sm text-gray-400", "{count(items.len(), noun)}" }
        ul { "aria-label": "Selected {noun.other}", class: ROW_LIST,
            for item in &items {
                {row(item, previewed == Some(item.id), run)}
            }
        }
        div { class: "shrink-0",
            Picker {
                label: format!("Add more {}", noun.other),
                name: format!("{}-add", noun.other),
                accept: tool.accept,
                multiple: true,
                on_files: add,
            }
        }
    };
    panes(Panes {
        input: listing,
        picker: process_button(tool, run, items.len()),
        output: items
            .iter()
            .find(|item| Some(item.id) == previewed)
            .map_or_else(|| rsx! {}, |item| live_preview(tool, run, item)),
        output_footer: None,
        rail: true,
    })
}
