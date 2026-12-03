//! What the Tool draws, in the order `main` lays it out: the fields, the preview
//! and the CSS. The preview's templates, gap and alignment are set as style
//! properties (ADR-0034 §11), which the browser parses as CSS values and
//! ignores when they are not one; the visitor's own text is never made part of
//! a style string.

use dioxus::prelude::*;
use logic_css_grid::{Grid, item_color};
use ui::components::css_output_cell::{CssOutputCell, CssOutputSize};

use crate::controls::Controls;

/// The whole Tool for a state. What the visitor does is told to the handlers,
/// and the owner gives back a new state.
#[component]
pub(crate) fn Screen(
    grid: Grid,
    on_columns: EventHandler<String>,
    on_rows: EventHandler<String>,
    on_gap: EventHandler<String>,
    on_justify: EventHandler<String>,
    on_align: EventHandler<String>,
    on_items: EventHandler<String>,
) -> Element {
    rsx! {
        div { class: "flex w-full grow flex-col gap-4",
            Controls {
                grid: grid.clone(),
                on_columns,
                on_rows,
                on_gap,
                on_justify,
                on_align,
                on_items,
            }
            Preview { grid: grid.clone() }
            CssOutputCell {
                copy_label: "CSS",
                value: grid.css(),
                size: CssOutputSize::Compact,
            }
        }
    }
}

/// The grid with its items. Each style is a property of its own.
#[component]
fn Preview(grid: Grid) -> Element {
    rsx! {
        div {
            class: "min-h-[200px] rounded-lg border border-gray-800 bg-gray-950 p-4",
            display: "grid",
            align_items: grid.align_items.value(),
            gap: grid.gap_css(),
            grid_template_columns: "{grid.columns}",
            grid_template_rows: "{grid.rows}",
            justify_items: grid.justify_items.value(),
            for index in 0..grid.item_count() {
                div {
                    key: "{index}",
                    class: "flex min-h-[60px] items-center justify-center rounded-lg text-body-sm font-bold text-white",
                    background_color: item_color(index),
                    "{index + 1}"
                }
            }
        }
    }
}

#[cfg(test)]
mod tests;
