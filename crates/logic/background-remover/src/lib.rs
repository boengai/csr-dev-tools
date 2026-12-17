//! What Background Remover decides without a browser: `main`'s
//! `BackgroundRemover/index.tsx` and `utils/background-removal.ts`. The model
//! runs in `worker-bg-removal`, whose bytes are laid out here for the Tool's
//! side: the request it takes and the answer it gives.

/// The toast and the refusal for a file that is not an image, `main`'s words.
pub const NOT_AN_IMAGE: &str = "Please select an image file (PNG, JPG, or WEBP)";
/// What the status slot says for every run that fails, `main`'s `errorLabel`.
pub const FAILED: &str = "Background removal failed. Try a different image.";
/// The name of the downloaded file, `main`'s `getDownloadFilename`.
pub const DOWNLOAD_NAME: &str = "background-removed.png";
/// The custom colour a file starts with, `main`'s `INITIAL_CONTROLS`.
pub const INITIAL_COLOUR: &str = "#ff0000";

/// The most pixels an image may have. The answer is four bytes a pixel and is
/// copied into the page's memory, which never shrinks, and an allocation that
/// fails there ends the page. The same bound as the other image Tools (`main`'s
/// own `MAX_SOURCE_PIXELS`); `main` bounds nothing here.
const MAX_PIXELS: u64 = 1 << 26;

/// The most bytes a picked file may hold. The whole file is read into memory
/// before anything about it is known, and sent to the worker, where it is held
/// again and decoded, so a larger one is refused where it is picked. `main`
/// bounds nothing (#927). A photograph of the most pixels the Tool takes is far under it.
pub const MAX_FILE_BYTES: u64 = 64 << 20;

/// How the worker's refusal begins when the model could not be fetched or
/// loaded, whether the network failed, the response stalled past its deadline or
/// the bytes were not a model. The Tool says that one reason, and not
/// [`FAILED`], which blames the image.
pub const MODEL_FAILED: &str = "Failed to load the model";

/// What the status slot says when the model could not be loaded, given the
/// worker's refusal `message`: the reason, and how to try again. A removal that
/// failed is not kept, so the next run asks the worker again.
pub fn model_retry(message: &str) -> String {
    format!("{message}. Change the background or add the image again to retry.")
}

/// Whether an image of this size is one to send to the worker.
pub fn fits(width: u32, height: u32) -> bool {
    u64::from(width) * u64::from(height) <= MAX_PIXELS
}

/// What is put behind the cut-out, `main`'s `BgOption`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Background {
    #[default]
    Transparent,
    White,
    Custom,
}

impl Background {
    /// The choices, in `main`'s order.
    pub const ALL: [Self; 3] = [Self::Transparent, Self::White, Self::Custom];

    /// The choice's `value`, which its radio button holds.
    pub fn value(self) -> &'static str {
        match self {
            Self::Transparent => "transparent",
            Self::White => "white",
            Self::Custom => "custom",
        }
    }

    /// What is read beside the radio button.
    pub fn label(self) -> &'static str {
        match self {
            Self::Transparent => "Transparent",
            Self::White => "White",
            Self::Custom => "Custom",
        }
    }

    /// The choice of a `value`.
    pub fn from_value(value: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|choice| choice.value() == value)
    }

    /// The colour to draw under the cut-out, or none to leave it as it is.
    /// `custom` is the colour control's.
    pub fn colour(self, custom: &str) -> Option<&str> {
        match self {
            Self::Transparent => None,
            Self::White => Some("#ffffff"),
            Self::Custom => Some(custom),
        }
    }
}

/// The worker's one operation, the first byte of a request.
const REMOVE: u8 = 1;
/// The bit of an answer's flags that asks for the worker to be dropped.
const RECYCLE: u8 = 1;

/// The request for the image file `image` of `mime_type`:
/// `[1][URL length, u16 LE][model URL][type length, u8][type][file]`. A type
/// that is not an image's is refused, as `main`'s `removeBackground` refuses it
/// before the worker hears of it.
pub fn request(model_url: &str, mime_type: &str, image: &[u8]) -> Result<Vec<u8>, &'static str> {
    if !mime_type.starts_with("image/") {
        return Err(NOT_AN_IMAGE);
    }
    let (Ok(url), Ok(kind)) = (
        u16::try_from(model_url.len()),
        u8::try_from(mime_type.len()),
    ) else {
        return Err(FAILED);
    };
    let parts: [&[u8]; 6] = [
        &[REMOVE],
        &url.to_le_bytes(),
        model_url.as_bytes(),
        &[kind],
        mime_type.as_bytes(),
        image,
    ];
    Ok(parts.concat())
}

/// The worker's answer: the image's colours with the mask as alpha.
#[derive(Debug, PartialEq, Eq)]
pub struct Cutout {
    /// The worker's memory grew too far: drop it once it has no other work.
    pub recycle: bool,
    pub width: u32,
    pub height: u32,
    /// `width` × `height` × 4 bytes.
    pub rgba: Vec<u8>,
}

/// The cut-out in `[flags][width, u32 LE][height, u32 LE][RGBA]`, or `None` for
/// bytes that are not that. The pixels stay where they are: no second copy of
/// them is made.
pub fn answer(mut bytes: Vec<u8>) -> Option<Cutout> {
    let &[flags, w0, w1, w2, w3, h0, h1, h2, h3] = bytes.first_chunk()?;
    let width = u32::from_le_bytes([w0, w1, w2, w3]);
    let height = u32::from_le_bytes([h0, h1, h2, h3]);
    let pixels = u64::from(width)
        .checked_mul(u64::from(height))?
        .checked_mul(4)?;
    bytes.drain(..9);
    if pixels == 0 || u64::try_from(bytes.len()).ok()? != pixels {
        return None;
    }
    Some(Cutout {
        recycle: flags & RECYCLE != 0,
        width,
        height,
        rgba: bytes,
    })
}

#[cfg(test)]
mod tests;
