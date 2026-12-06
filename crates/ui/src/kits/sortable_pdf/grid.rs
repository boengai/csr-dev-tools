//! The grid of a Tool's cards, and Combine PDF's pages in it.

use dioxus::prelude::*;

use super::cards::{LoadingCard, LoadingFile, PageCard};
use super::pages::PdfPages;
use crate::primitives::sortable_grid::{Move, SortableGrid, SortableItem};

/// The sortable grid, with the cards of the files that are still being read
/// after the sortable ones, and in place of both, `empty`, when there are none.
/// `children` are the cards, one [`ThumbCard`](super::ThumbCard) for each of
/// `items`, in the same order.
///
/// ```no_run
/// # use dioxus::prelude::*;
/// # use ui::kits::sortable_pdf::{SortablePdfGrid, ThumbCard, use_pdf_pages};
/// fn pages() -> Element {
///     let pages = use_pdf_pages();
///     rsx! {
///         SortablePdfGrid {
///             items: pages.bag().sortable(),
///             on_move: move |change| pages.bag().apply(change),
///             loading: pages.loading(),
///             empty: rsx! { p { "No PDFs added yet" } },
///             for item in pages.bag().items() {
///                 ThumbCard {
///                     key: "{item.id}",
///                     id: item.id.clone(),
///                     alt: item.file_name.clone(),
///                     src: item.thumbnail.url().to_owned(),
///                     remove_label: "Remove {item.file_name}",
///                     on_remove: |()| {},
///                 }
///             }
///         }
///     }
/// }
/// ```
#[component]
pub fn SortablePdfGrid(
    items: Vec<SortableItem>,
    on_move: EventHandler<Move>,
    #[props(default)] loading: Vec<LoadingFile>,
    empty: Option<Element>,
    children: Element,
) -> Element {
    if items.is_empty() && loading.is_empty() {
        return rsx! {
            {empty}
        };
    }
    rsx! {
        SortableGrid { items, on_move,
            {children}
            for file in loading {
                LoadingCard { key: "loading-{file.id}", file_name: file.file_name }
            }
        }
    }
}

/// The grid of Combine PDF: a [`PageCard`] for each page of `pages`, which a
/// person puts in order, and removes. `empty` says what to do while it holds
/// none.
#[component]
pub fn PageGrid(pages: PdfPages, empty: Option<Element>) -> Element {
    let bag = pages.bag();
    rsx! {
        SortablePdfGrid {
            items: bag.sortable(),
            on_move: move |change| bag.apply(change),
            loading: pages.loading(),
            empty,
            for (place, item) in bag.items().into_iter().enumerate() {
                PageCard {
                    key: "{item.id}",
                    id: item.id.clone(),
                    file_name: item.file_name.clone(),
                    page_index: item.page_index,
                    src: item.thumbnail.url().to_owned(),
                    position: place + 1,
                    on_remove: {
                        let id = item.id.clone();
                        move |()| bag.remove(&id)
                    },
                }
            }
        }
    }
}
