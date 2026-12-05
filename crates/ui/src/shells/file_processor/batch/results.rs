//! The results step: a row for each file with its reason or its Download, the
//! original beside the result picked, and Download ZIP
//! (`docs/ux/file-processor.md`).

use std::rc::Rc;

use dioxus::prelude::*;

use super::compare::{Pane, compare, original_pane, thumb};
use super::file::Item;
use super::format::{count, details, dimensions, file_size};
use super::made::Made;
use super::queue::ROW_LIST;
use super::save::save_one;
use super::state::{BatchRun, Finished, Outcome};
use super::{BatchProps, Controls};
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::icons::{ArrowIcon, DownloadIcon};
use crate::shells::file_processor::work::{Panes, panes};

/// A file that was made: a button that compares it, and one that saves it.
fn done_row<C: Controls>(
    file: &Rc<Finished>,
    made: &Rc<Made>,
    shown: bool,
    run: BatchRun<C>,
) -> Element {
    let id = file.item.id;
    let (name, output) = (made.name(), made.output());
    let (source_name, saving) = (
        &file.item.name,
        format!(
            "{} → {}",
            file_size(file.item.size),
            file_size(output.bytes.len() as u64)
        ),
    );
    let summary = details([dimensions(output.width, output.height), Some(saving)]);
    let made = Rc::clone(made);
    rsx! {
        li {
            key: "{id}",
            class: "flex w-64 shrink-0 items-center gap-1 tablet:w-full",
            button {
                class: "flex min-w-0 grow items-center gap-2 rounded-sm border p-1 text-left transition-colors",
                class: if shown { "border-primary bg-gray-900" } else { "border-gray-800 hover:bg-gray-900" },
                "aria-label": "Compare {source_name}",
                "aria-pressed": "{shown}",
                r#type: "button",
                onclick: move |_| run.s().picked_result.set(Some(id)),
                {thumb(made.url(), name)}
                span { class: "flex min-w-0 grow flex-col",
                    span { class: "truncate text-body-sm text-gray-300", "{source_name}" }
                    span { class: "truncate text-body-xs text-gray-500", "{summary}" }
                }
            }
            div { class: "shrink-0",
                Button {
                    aria_label: format!("Download {name}"),
                    icon: rsx! {
                        DownloadIcon {}
                    },
                    size: ButtonSize::Small,
                    on_click: {
                        let made = Rc::clone(&made);
                        move |()| save_one(&made)
                    },
                }
            }
        }
    }
}

/// A file that failed: its name and why.
fn failed_row(file: &Finished, reason: &str) -> Element {
    let name = &file.item.name;
    rsx! {
        li {
            key: "{file.item.id}",
            class: "flex w-64 shrink-0 items-center gap-2 rounded-sm border border-gray-800 p-1 tablet:w-full",
            div { class: "size-15 shrink-0 rounded-sm bg-gray-800" }
            span { class: "flex min-w-0 grow flex-col",
                span { class: "truncate text-body-sm text-gray-300", "{name}" }
                span { class: "text-body-xs text-error", "Failed: {reason}" }
            }
        }
    }
}

/// The original of a result, and the result.
fn before_and_after<C: Controls>(tool: &BatchProps<C>, item: &Item, made: &Made) -> Element {
    let output = made.output();
    let result = Pane {
        caption: tool.result_label.to_owned(),
        url: made.url(),
        stale: false,
        status: None,
        details: Some(details([
            Some(made.name().to_owned()),
            dimensions(output.width, output.height),
            Some(file_size(output.bytes.len() as u64)),
        ])),
    };
    compare("Before and after", false, &original_pane(item), &result)
}

/// The results: the list, "Change settings" under it, and the original beside
/// the result picked.
pub(super) fn results<C: Controls>(tool: &BatchProps<C>, run: BatchRun<C>) -> Element {
    let all = run.s().results.cloned();
    let live = run.items();
    let done: Vec<&Rc<Finished>> = all.iter().filter(|file| file.made().is_some()).collect();
    let picked = *run.s().picked_result.read();
    let shown = done
        .iter()
        .find(|file| Some(file.item.id) == picked)
        .or(done.first())
        .copied();
    let shown_id = shown.map(|file| file.item.id);
    let listing = rsx! {
        p {
            "aria-live": "polite",
            class: "shrink-0 text-body-sm text-gray-300",
            "{done.len()} of {count(all.len(), tool.noun)} ready"
        }
        ul { "aria-label": "Results", class: ROW_LIST,
            for file in &all {
                match &file.outcome {
                    Outcome::Done(made) => done_row(file, made, shown_id == Some(file.item.id), run),
                    Outcome::Failed(reason) => failed_row(file, reason),
                }
            }
        }
    };
    let footer = rsx! {
        Button {
            block: true,
            icon: rsx! {
                ArrowIcon {}
            },
            on_click: move |()| run.back_to_queue(),
            "Change settings"
        }
    };
    let several = done.len() > 1;
    let download = rsx! {
        Button {
            block: true,
            icon: rsx! {
                DownloadIcon {}
            },
            variant: ButtonVariant::Primary,
            on_click: {
                let shown = shown.and_then(|file| file.made()).map(Rc::clone);
                move |()| match (several, &shown) {
                    (true, _) => run.download_all(),
                    (false, Some(made)) => save_one(made),
                    (false, None) => {}
                }
            },
            if several {
                "Download ZIP"
            } else {
                "Download"
            }
        }
    };
    panes(Panes {
        input: listing,
        picker: footer,
        output: shown
            .and_then(|file| {
                // The scan may have finished after the run began: the queue's
                // item has the thumbnail and size the run's copy was without.
                let item = live
                    .iter()
                    .find(|item| item.id == file.item.id)
                    .unwrap_or(&file.item);
                Some(before_and_after(tool, item, file.made()?))
            })
            .unwrap_or_else(|| rsx! {}),
        output_footer: Some(download),
        rail: true,
    })
}
