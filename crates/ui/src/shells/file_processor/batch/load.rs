//! Reading a queued file, one at a time: to learn its size and make its
//! thumbnail (`main`'s `readSize`), and to hand its image to the Tool.

use std::rc::Rc;

use dioxus::logger::tracing::warn;
use platform::image::Image;
use platform::object_url::ObjectUrl;

use super::file::Item;
use crate::shells::file_processor::props::Source;

/// The most a file may hold to be read. The whole file is in memory while it is
/// decoded, and more than once, so a file past this fails by itself instead of
/// taking the page with it.
pub(super) const MAX_FILE_BYTES: u64 = 128 * 1024 * 1024;

/// `main`'s `describeError` for a failure with no message.
pub(super) const UNREADABLE: &str = "Could not process this file";

/// Why a file past [`MAX_FILE_BYTES`] has no result.
pub(super) const TOO_LARGE: &str = "Image is too large to process";

/// What reading a file taught: its size in pixels, and an image to show it by.
pub(super) struct Scanned {
    pub(super) dims: (u32, u32),
    pub(super) thumb: Option<ObjectUrl>,
}

/// The bytes of the file and its decoded image. The image is `None` for a file
/// the browser cannot decode, which stays queued: the Tool says why it fails.
async fn read(item: &Item) -> Result<(Vec<u8>, Option<Image>), String> {
    if item.size > MAX_FILE_BYTES {
        return Err(TOO_LARGE.to_owned());
    }
    let bytes = item.reader.read().await.map_err(|error| {
        warn!("a file could not be read: {error}");
        UNREADABLE.to_owned()
    })?;
    let image = platform::image::decode(&bytes, &item.mime_type)
        .await
        .inspect_err(|error| warn!("an image could not be decoded: {error}"))
        .ok();
    Ok((bytes, image))
}

/// Reads the file for its size and a thumbnail, and lets go of the bytes and
/// the image. `None` when it cannot be read: the file stays queued, as `main`'s
/// does, and the run fails it by itself.
pub(super) async fn scan(item: &Item) -> Option<Scanned> {
    let (bytes, image) = read(item).await.ok()?;
    let dims = image
        .as_ref()
        .map_or((0, 0), |image| (image.width(), image.height()));
    let thumb = ObjectUrl::new(&bytes, &item.mime_type)
        .inspect_err(|error| warn!("an image has no preview URL: {error}"))
        .ok();
    Some(Scanned { dims, thumb })
}

/// The file as the Tool is handed it: its bytes and its decoded image, when the
/// browser could decode it. It has no preview URL, which the queue made.
pub(super) async fn load_source(item: &Item) -> Result<Rc<Source>, String> {
    let (bytes, image) = read(item).await?;
    let size = image
        .as_ref()
        .map_or((0, 0), |image| (image.width(), image.height()));
    let source = Source::new(
        item.name.clone(),
        item.size,
        item.mime_type.clone(),
        Rc::from(bytes),
        size,
        None,
    );
    Ok(Rc::new(match image {
        Some(image) => source.with_image(image),
        None => source,
    }))
}
