//! Combine PDF's pages: each file is opened in pdf.js, and each of its pages is
//! drawn as a thumbnail that becomes an item of the bag, `main`'s `readPdfPages`.

use std::rc::Rc;

use bridges::pdfjs;
use dioxus::core::Task;
use dioxus::prelude::*;
use platform::file::FileRef;
use platform::object_url::ObjectUrl;

use super::ahead::in_order;
use super::bag::{Entry, SortableBag, use_sortable_bag};
use super::cards::LoadingFile;

/// A thumbnail's scale: its size in pixels over the page's in points.
const THUMBNAIL_SCALE: f64 = 0.3;

/// The picture of one page, as an object URL. The browser holds its bytes until
/// the last copy of the thumbnail is dropped, which revokes the URL.
#[derive(Clone, Debug)]
pub struct Thumbnail(Rc<ObjectUrl>);

impl Thumbnail {
    /// Draws `png` as a URL an `<img>` can show, or `None` if the browser
    /// would not make one.
    pub(super) fn of_png(png: &[u8]) -> Option<Self> {
        ObjectUrl::new(png, "image/png")
            .ok()
            .map(|url| Self(Rc::new(url)))
    }

    pub fn url(&self) -> &str {
        self.0.as_str()
    }
}

impl PartialEq for Thumbnail {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

/// One page of one of the files, as a card of the grid.
#[derive(Clone, Debug)]
pub struct PageItem {
    /// Names the card, and is not the page's place in its file.
    pub id: String,
    /// The file the page is in, which the Tool reads when it makes the PDF.
    pub file: FileRef,
    /// Names the added file, as `main` names it by its `File` object: the pages
    /// of one file share it, and no page of another does, even one of the
    /// same name. A [`FileRef`] cannot be compared, so this is how a Tool tells
    /// which of its pages are of one file.
    pub file_id: u64,
    /// The file's name.
    pub file_name: String,
    /// The page's place in its file, from 0.
    pub page_index: u32,
    pub thumbnail: Thumbnail,
}

/// A page is the one its `id` names: the card is made once, and nothing about
/// it changes. A field that can change after the card is made must join this
/// comparison, or its edit would not hold Download back. A [`FileRef`] cannot be compared, which is why the rest is left
/// out; it is what lets a Tool tell the cards it compiled from the cards it has
/// now.
impl PartialEq for PageItem {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

impl Entry for PageItem {
    fn id(&self) -> &str {
        &self.id
    }

    fn label(&self) -> &str {
        &self.file_name
    }
}

/// The pages of the files a person added, and the files that are being read.
/// It is a handle to signals, so it is `Copy`, and it ends with the component
/// that made it, which cancels what is still being read.
#[derive(Clone, Copy, PartialEq)]
pub struct PdfPages {
    bag: SortableBag<PageItem>,
    loading: Signal<Vec<LoadingFile>>,
    /// The reads, to cancel when the Tool is reset. A finished one stays, and
    /// cancelling it does nothing.
    reading: Signal<Vec<Task>>,
    /// Names the next page, and the next file being read.
    counter: Signal<u64>,
}

/// An empty `PdfPages`, owned by the component that calls it.
pub fn use_pdf_pages() -> PdfPages {
    PdfPages {
        bag: use_sortable_bag(),
        loading: use_signal(Vec::new),
        reading: use_signal(Vec::new),
        counter: use_signal(|| 0),
    }
}

impl PdfPages {
    /// The pages, in the order the person put them, and the skipped files.
    pub fn bag(self) -> SortableBag<PageItem> {
        self.bag
    }

    /// The files that are being read: each has a card that cannot be moved.
    pub fn loading(&self) -> Vec<LoadingFile> {
        self.loading.read().clone()
    }

    /// Takes the files a person picked or dropped: the ones that are not PDFs
    /// are skipped, and the pages of each of the others are added in the
    /// order the files came, as each is read.
    ///
    /// A file that is not a PDF, is damaged or needs a password is skipped
    /// whole: none of its pages is added.
    pub fn add(mut self, files: Vec<FileRef>) {
        let files = self.bag.accept(files, &["pdf"]);
        if files.is_empty() {
            return;
        }
        let waiting: Vec<(u64, FileRef)> = files
            .into_iter()
            .map(|file| (self.next_id(), file))
            .collect();
        self.loading.write().extend(
            waiting
                .iter()
                .map(|(id, file)| LoadingFile::new(*id, file.name())),
        );
        // Two reads at once: the next file's pdf.js worker starts while this
        // one's pages are drawn. The pages are added in the order picked.
        let task = spawn(async move {
            let reads = waiting.into_iter().map(|(id, file)| async move {
                let pages = read_pages(&file).await;
                (id, file, pages)
            });
            in_order(reads, |(id, file, pages)| {
                self.loading.write().retain(|loading| loading.id != id);
                match pages {
                    Some(thumbnails) => {
                        let name = file.name();
                        let items = (0..)
                            .zip(thumbnails)
                            .map(|(page_index, thumbnail)| PageItem {
                                id: format!("page-{}", self.next_id()),
                                file: file.clone(),
                                file_id: id,
                                file_name: name.clone(),
                                page_index,
                                thumbnail,
                            })
                            .collect();
                        self.bag.add(items);
                    }
                    None => self.bag.reject(&file.name()),
                }
            })
            .await;
        });
        self.reading.write().push(task);
    }

    /// Cancels what is being read, which closes its documents, and empties the
    /// pages, so that the thumbnails' URLs are revoked.
    pub fn reset(mut self) {
        for task in std::mem::take(&mut *self.reading.write()) {
            task.cancel();
        }
        self.loading.write().clear();
        self.bag.reset();
    }

    fn next_id(mut self) -> u64 {
        let next = *self.counter.peek() + 1;
        self.counter.set(next);
        next
    }
}

/// Starts the downloads that reading a PDF will need, for a person who has
/// just pressed the button that opens the file picker: pdf.js and its worker
/// file load while they choose, and not when the page opens, so a visitor who
/// never picks a file downloads neither. A first visit then draws the
/// thumbnails without waiting for them.
pub(super) fn warm_pdfjs() {
    pdfjs::warm(
        &platform::bridges::PDFJS.to_string(),
        &platform::bridges::PDFJS_WORKER.to_string(),
    );
}

/// Every page of `file` as a thumbnail, or `None` if the file cannot be used.
async fn read_pages(file: &FileRef) -> Option<Vec<Thumbnail>> {
    let bytes = file.read().await.ok()?;
    let pages = draw_pages(&bytes, THUMBNAIL_SCALE).await.ok();
    drop(bytes);
    pages
}

/// Every page of the PDF in `bytes` drawn at `scale` (the page's size in pixels
/// over its size in points), or why they were not, pdf.js's message unchanged.
/// The document is closed when this ends, however it ends, and when the future
/// is dropped, which is what cancelling the work does.
pub(super) async fn draw_pages(bytes: &[u8], scale: f64) -> Result<Vec<Thumbnail>, String> {
    let doc = pdfjs::open(
        &platform::bridges::PDFJS.to_string(),
        &platform::bridges::PDFJS_WORKER.to_string(),
        bytes,
    )
    .await
    .map_err(|error| error.to_string())?;
    let mut pages = Vec::new();
    for index in 0..doc.page_count() {
        let page = doc
            .render_page(index, scale)
            .await
            .map_err(|error| error.to_string())?;
        pages.push(Thumbnail::of_png(&page.png).ok_or("Failed to render page")?);
    }
    // The pages are drawn, and nothing is left to do if it will not close.
    drop(doc.close().await);
    Ok(pages)
}
