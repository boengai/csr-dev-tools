//! `ComparatorShell`, `main`'s `src/components/common/comparator/` (the spec,
//! `docs/ux/comparator.md`): two texts in, their difference out as you type.
//! The two texts sit side by side above the diff, which is drawn as rows of one
//! line of each text, and copied as the unified diff. Each kind a later Tool
//! needs lands in its own `ui(comparator)` PR (ADR-0038 §3).

mod diff;
mod grid;
mod run;
mod saved;
mod view;

use dioxus::prelude::*;
use registry::StorageKey;

pub use self::diff::{Change, Diff, DiffCell, DiffRow, DiffSpan, Mark};
use self::run::{Compute, Open, use_compare};
use self::saved::open_local;
pub use self::view::{Over, Shape, thousands, too_large};
use crate::components::code_field::CodeField;
use crate::components::tool_status::ToolStatus;
use crate::entry::{Comparator, ToolView};
use crate::frame::tool_frame::ToolFrame;

/// The props of a comparator Tool, `main`'s `ComparatorShellProps`. Its
/// `compute` takes the original text and the modified one, which are not both
/// blank, and returns the diff, or why there is none: the reason is shown in
/// the status slot, and the diff is cleared.
pub struct ComparatorShellProps {
    pub title: String,
    pub description: Option<String>,
    /// The tile's button that opens the Tool.
    pub trigger_label: &'static str,
    /// A sample of the original text, shown while the field is empty.
    pub original_placeholder: String,
    pub modified_placeholder: String,
    pub compute: fn(&str, &str) -> Result<Diff, String>,
}

/// What the shell draws: a Tool's props, and where it saves its texts.
#[derive(Props, Clone)]
struct ShellProps {
    title: String,
    description: Option<String>,
    trigger_label: &'static str,
    original_placeholder: String,
    modified_placeholder: String,
    compute: Compute,
    storage_key: StorageKey,
    open: Open,
}

impl PartialEq for ShellProps {
    fn eq(&self, other: &Self) -> bool {
        self.title == other.title
            && self.description == other.description
            && self.trigger_label == other.trigger_label
            && self.original_placeholder == other.original_placeholder
            && self.modified_placeholder == other.modified_placeholder
            && std::ptr::fn_addr_eq(self.compute, other.compute)
            && self.storage_key == other.storage_key
            && std::ptr::fn_addr_eq(self.open, other.open)
    }
}

impl ToolView<Comparator> {
    /// A Comparator Tool's view, its texts saved under `storage_key` as
    /// `{"original": …, "modified": …}` (`main`'s `storageKey`): read on mount,
    /// written 300 ms after typing stops, and flushed when the Tool closes or
    /// the page is left. Both are code, as `main`'s are.
    pub fn comparator_saved(props: ComparatorShellProps, storage_key: StorageKey) -> Self {
        let ComparatorShellProps {
            title,
            description,
            trigger_label,
            original_placeholder,
            modified_placeholder,
            compute,
        } = props;
        Self::new(rsx! {
            ComparatorShell {
                title,
                description,
                trigger_label,
                original_placeholder,
                modified_placeholder,
                compute,
                storage_key,
                open: open_local as Open,
            }
        })
    }
}

#[expect(non_snake_case, reason = "a component, named as one")]
fn ComparatorShell(props: ShellProps) -> Element {
    let ShellProps {
        title,
        description,
        trigger_label,
        original_placeholder,
        modified_placeholder,
        compute,
        storage_key,
        open,
    } = props;
    let mut compare = use_compare(compute, open, storage_key.as_str());
    // One handler each for the shell's life: a fresh one on every keystroke
    // would stay allocated until the Tool closes.
    let on_original = use_callback(move |text: String| compare.type_original(text));
    let on_modified = use_callback(move |text: String| compare.type_modified(text));
    // A bridge that cannot draw an editor is no input error, but it is why there
    // is no diff, so the status slot says so.
    let on_fault = use_callback(move |message: String| compare.fail(message));
    let (diff, error) = match compare.output() {
        Ok(diff) => (diff, None),
        // A stale diff beside an error would read as valid output.
        Err(error) => (None, Some(error)),
    };
    let notices = diff
        .as_ref()
        .map_or_else(Vec::new, |diff| diff.notices.clone());
    rsx! {
        ToolFrame {
            title,
            description,
            triggers: vec![trigger_label],
            // Clears both texts.
            on_reset: move |()| compare.reset(),
            div { class: "flex w-full grow flex-col gap-4",
                ToolStatus { error, notices }
                div { class: "flex min-h-0 min-w-0 flex-1 flex-col gap-6 tablet:flex-row",
                    div { class: "flex min-h-0 min-w-0 flex-1 flex-col gap-2",
                        CodeField {
                            label: "Original",
                            name: "original",
                            placeholder: original_placeholder,
                            value: compare.original(),
                            on_input: on_original,
                            on_fault,
                        }
                    }
                    div { class: "flex min-h-0 min-w-0 flex-1 flex-col gap-2",
                        CodeField {
                            label: "Modified",
                            name: "modified",
                            placeholder: modified_placeholder,
                            value: compare.modified(),
                            on_input: on_modified,
                            on_fault,
                        }
                    }
                }
                div { class: "border-t-2 border-dashed border-gray-900" }
                div { class: "flex min-h-0 min-w-0 flex-1 flex-col gap-2",
                    {grid::output(diff.as_ref())}
                }
            }
        }
    }
}

#[cfg(test)]
mod tests;
