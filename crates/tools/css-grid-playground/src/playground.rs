//! The Tool's body: the state it holds and the page drawn for it.

use dioxus::prelude::*;
use logic_css_grid::{Align, Grid};

use crate::view::Screen;

/// The state of the Tool, which lives as long as the body is shown: the grid.
#[component]
pub(crate) fn Playground() -> Element {
    let mut grid = use_signal(Grid::default);
    rsx! {
        Screen {
            grid: grid(),
            on_columns: move |text: String| grid.write().columns = text,
            on_rows: move |text: String| grid.write().rows = text,
            on_gap: move |text: String| grid.write().set_gap(&text),
            on_justify: move |value: String| {
                if let Some(align) = Align::from_value(&value) {
                    grid.write().justify_items = align;
                }
            },
            on_align: move |value: String| {
                if let Some(align) = Align::from_value(&value) {
                    grid.write().align_items = align;
                }
            },
            on_items: move |text: String| grid.write().set_items(&text),
        }
    }
}
