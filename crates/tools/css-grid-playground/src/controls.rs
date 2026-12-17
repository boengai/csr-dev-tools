//! The fields above the preview, in the order `main` lays them out: the two
//! templates, the gap, the two alignments and the item count.

use dioxus::prelude::*;
use logic_css_grid::{Align, GAP_RANGE, Grid, ITEMS_RANGE};
use ui::components::text_field::TextField;
use ui::primitives::select::{Select, SelectOption};
use ui::primitives::slider::Slider;

/// The fields. What the visitor types or picks is told to the handlers, as
/// the text of the field.
#[component]
pub(crate) fn Controls(
    grid: Grid,
    on_columns: EventHandler<String>,
    on_rows: EventHandler<String>,
    on_gap: EventHandler<String>,
    on_justify: EventHandler<String>,
    on_align: EventHandler<String>,
    on_items: EventHandler<String>,
) -> Element {
    rsx! {
        div { class: "flex shrink-0 flex-col gap-3",
            TextField {
                label: "Columns",
                name: "grid-columns",
                placeholder: "1fr 1fr 1fr",
                value: grid.columns.clone(),
                on_input: on_columns,
            }
            TextField {
                label: "Rows",
                name: "grid-rows",
                placeholder: "auto auto",
                value: grid.rows.clone(),
                on_input: on_rows,
            }
            Slider {
                label: grid.gap_label(),
                min: GAP_RANGE.0,
                max: GAP_RANGE.1,
                value: grid.gap_text(),
                on_change: on_gap,
            }
            div { class: "flex gap-4",
                AlignSelect {
                    label: "Justify Items",
                    id: "grid-justify",
                    value: grid.justify_items,
                    on_change: on_justify,
                }
                AlignSelect {
                    label: "Align Items",
                    id: "grid-align",
                    value: grid.align_items,
                    on_change: on_align,
                }
            }
            Slider {
                label: grid.items_label(),
                min: ITEMS_RANGE.0,
                max: ITEMS_RANGE.1,
                value: grid.items_text(),
                on_change: on_items,
            }
        }
    }
}

/// A select of the four alignments under its label, which names it.
#[component]
fn AlignSelect(
    label: &'static str,
    id: &'static str,
    value: Align,
    on_change: EventHandler<String>,
) -> Element {
    let options = Align::ALL
        .map(|align| SelectOption::new(align.value(), align.value()))
        .to_vec();
    rsx! {
        fieldset { class: "flex w-full flex-col gap-1",
            label {
                class: "flex min-h-8 shrink-0 items-center pl-2 text-gray-100",
                r#for: id,
                id: "{id}-label",
                "{label}"
            }
            Select {
                id,
                options,
                value: Some(value.value().to_owned()),
                on_change,
            }
        }
    }
}
