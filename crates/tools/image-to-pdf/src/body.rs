//! The Tool's body: the images, the PDF they make, and what is drawn for both.

use std::cell::Cell;
use std::rc::Rc;

use dioxus::logger::tracing::warn;
use dioxus::prelude::*;
use logic_image_pdf::{Layout, Rotation};
use platform::file::FileRef;
use platform::object_url::ObjectUrl;
use ui::kits::sortable_pdf::{
    Entry, SortableBag, SortablePdfGrid, SortablePdfLayout, use_pdf_compile, use_sortable_bag,
};
use ui::primitives::checkbox::Checkbox;

use crate::card::ImageCard;
use crate::make::{Image, make};

/// The kinds of file taken, `main`'s `/\.(png|jpe?g)$/i`.
const EXTENSIONS: [&str; 3] = ["png", "jpg", "jpeg"];

const ONE_PER_PAGE_ID: &str = "image-to-pdf-one-per-page";

/// An image of the grid.
#[derive(Clone, Debug)]
pub(crate) struct Item {
    id: String,
    name: String,
    size: u64,
    file: FileRef,
    /// The card's picture, revoked when the last copy of the item is dropped.
    thumbnail: Option<Rc<ObjectUrl>>,
    rotation: Rotation,
}

impl Item {
    fn new(id: String, file: FileRef) -> Self {
        let name = file.name();
        let thumbnail = ObjectUrl::of_file(&file)
            .inspect_err(|error| warn!("{name} has no thumbnail: {error}"))
            .ok()
            .map(Rc::new);
        Self {
            id,
            name,
            size: file.size(),
            file,
            thumbnail,
            rotation: Rotation::default(),
        }
    }

    fn image(self) -> Image<FileRef> {
        Image {
            name: self.name,
            rotation: self.rotation,
            file: self.file,
        }
    }
}

/// An image is the one its `id` names, turned as far as it is: its file, name
/// and picture do not change. A field that can change after the card is made
/// must join this comparison, or its edit would not hold Download back. A [`FileRef`] cannot be compared, and the compile
/// tells the cards it made its PDF of from the ones on screen by this.
impl PartialEq for Item {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id && self.rotation == other.rotation
    }
}

impl Entry for Item {
    fn id(&self) -> &str {
        &self.id
    }

    fn label(&self) -> &str {
        &self.name
    }
}

/// The state of the Tool, which lives as long as the body is shown.
#[component]
pub(crate) fn Body() -> Element {
    let bag = use_sortable_bag::<Item>();
    let one_per_page = use_signal(|| true);
    // The number of the next card, for its id.
    let next = use_hook(|| Rc::new(Cell::new(0_u64)));
    let compile = use_pdf_compile(
        move || (bag.items(), one_per_page()),
        |(items, _)| items.is_empty(),
        |(items, one_per_page)| {
            let layout = if one_per_page {
                Layout::OnePerPage
            } else {
                Layout::Grid
            };
            make(items.into_iter().map(Item::image).collect(), layout)
        },
    );
    rsx! {
        SortablePdfLayout {
            accept: "image/png,image/jpeg",
            bytes: compile.bytes(),
            compile_skipped: compile.skipped(),
            controls: rsx! {
                OnePerPage { checked: one_per_page }
            },
            error: compile.error(),
            filename_slug: "images",
            on_files: move |files| {
                let accepted = bag.accept(files, &EXTENSIONS);
                if !accepted.is_empty() {
                    let items = accepted
                        .into_iter()
                        .map(|file| {
                            let number = next.replace(next.get() + 1);
                            Item::new(format!("image-{number}"), file)
                        })
                        .collect();
                    bag.add(items);
                }
            },
            skipped: bag.skipped(),
            upload_label: "Select PNG or JPEG images",
            upload_name: "image-to-pdf-source",
            Grid { bag }
        }
    }
}

/// The cards, in the order their pages are in.
#[component]
fn Grid(bag: SortableBag<Item>) -> Element {
    rsx! {
        SortablePdfGrid { items: bag.sortable(), on_move: move |change| bag.apply(change),
            for (place, item) in bag.items().into_iter().enumerate() {
                ImageCard {
                    key: "{item.id}",
                    id: item.id.clone(),
                    name: item.name,
                    size: item.size,
                    src: item.thumbnail.map_or_else(String::new, |url| url.as_str().to_owned()),
                    rotation: item.rotation.degrees(),
                    page: place + 1,
                    on_remove: {
                        let id = item.id.clone();
                        move |()| bag.remove(&id)
                    },
                    on_rotate: move |()| bag.update(&item.id, |item| item.rotation = item.rotation.next()),
                }
            }
        }
    }
}

/// The one control: whether each image has a page of its own.
#[component]
fn OnePerPage(checked: Signal<bool>) -> Element {
    rsx! {
        label {
            class: "flex cursor-pointer items-center gap-2 text-body-xs text-gray-300",
            r#for: ONE_PER_PAGE_ID,
            Checkbox {
                checked: checked(),
                id: ONE_PER_PAGE_ID,
                on_change: move |on| checked.set(on),
            }
            "1 image per page"
        }
    }
}
