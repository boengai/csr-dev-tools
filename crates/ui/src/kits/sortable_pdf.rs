//! The sortable PDF kit, `main`'s `SortablePdfShell` (`CONTEXT.md` → "Sortable
//! PDF shell"): "upload N files, put them in order, see the PDF they make and
//! download it", which Combine PDF and Image to PDF are made of.
//!
//! A Tool builds its own `custom` view from these parts, and keeps what is its
//! own: what its compile does with the cards, its cards' extra rows and its
//! controls.
//!
//! - [`SortablePdfLayout`]: the status slot, the upload button with the Tool's
//!   cards under it, and the output pane: its controls, [`DownloadPdfButton`]
//!   and [`PdfBytesPreview`], two views of the one [`PdfBytes`] the Tool
//!   compiled. An error hides both, so that no download is of bytes the
//!   source no longer makes. A PDF that is out of date, from the render of an
//!   edit until the compile of that edit lands, keeps the preview and the
//!   button on screen, and the button is unavailable (`aria-disabled`, not
//!   `disabled`, so focus stays on it): `main`'s invariant 4, #882.
//! - [`use_pdf_compile`]: the Tool's compile, debounced and stale-safe, which
//!   gives the layout its `bytes` (a [`CompiledPdf`]: the PDF, and whether the
//!   input has changed since it was made), `compile_skipped` and `error`.
//! - [`SortableBag`], `main`'s `useSortableItems`: the items, in order, and the
//!   names of the files that were skipped.
//! - [`SortablePdfGrid`] holds the cards, one [`ThumbCard`] for each of the
//!   bag's items, and the [`LoadingFile`]s that are not sortable yet.
//! - [`use_pdf_pages`] and [`PageGrid`]: Combine PDF's pages. Each file is
//!   opened in pdf.js, two files at a time, each page is drawn as a thumbnail
//!   at scale 0.3, and each becomes a [`PageItem`] of the bag, in the order the
//!   files were picked.
//!
//! Every object URL a thumbnail or a preview page holds is revoked when it is
//! dropped, and a pdf.js document is closed when the work that opened it ends,
//! is cancelled or is dropped.

mod ahead;
mod bag;
mod bytes;
mod cards;
mod compile;
mod download;
mod grid;
mod layout;
mod pages;
mod preview;
#[cfg(test)]
mod tests;

pub use self::bag::{Entry, SortableBag, skipped_notice, use_sortable_bag};
pub use self::bytes::{CompiledPdf, PdfBytes};
pub use self::cards::{LoadingCard, LoadingFile, PageCard, ThumbCard, ThumbFit};
pub use self::compile::{Compile, Compiled, use_pdf_compile};
pub use self::download::DownloadPdfButton;
pub use self::grid::{PageGrid, SortablePdfGrid};
pub use self::layout::SortablePdfLayout;
pub use self::pages::{PageItem, PdfPages, Thumbnail, use_pdf_pages};
pub use self::preview::PdfBytesPreview;
