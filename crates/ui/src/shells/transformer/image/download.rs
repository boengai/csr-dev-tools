//! Download of an image output: the file is the bytes of the image's data URL.

use super::ImageView;
use super::data_url;

/// Hands the image's file to `save`, with its type and its name, and says
/// whether the browser took it. An image whose URL has no bytes to give is not
/// saved. `save` is the platform's, and a test's.
pub(super) fn download(
    image: &ImageView<'_>,
    save: impl FnOnce(&[u8], &str, &str) -> bool,
) -> bool {
    data_url::decode(image.src)
        .is_some_and(|(mime_type, bytes)| save(&bytes, &mime_type, image.filename))
}
