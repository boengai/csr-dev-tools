//! The `image` output, `main`'s `kind: 'image'` in `GeneratorOutput.tsx`: what a
//! Tool makes for it, and what pressing one of its Downloads does. The preview
//! is drawn from the data URL the Tool gives, so the output holds no object URL
//! to revoke. A file is built when its button is pressed and never before, so a
//! PNG's canvas never slows the preview.

use std::future::Future;
use std::pin::Pin;
use std::rc::Rc;

use dioxus::logger::tracing::warn;

use super::props::{DrawTypedOptions, LiveProps};

/// A file a Download saves.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PictureFile {
    /// The type the browser is told the file has.
    pub mime_type: String,
    pub bytes: Vec<u8>,
}

/// Builds a file when its button is pressed: `main`'s `blob`. It is async
/// because encoding a canvas is. The reason it fails is logged and never shown.
type Build = Rc<dyn Fn() -> Pin<Box<dyn Future<Output = Result<PictureFile, String>>>>>;

/// One Download of an image output, `main`'s `GeneratorImageDownload`.
#[derive(Clone)]
pub struct PictureDownload {
    /// What the button says ("Download PNG").
    pub label: &'static str,
    /// What the file is called, and what the toast names.
    pub filename: String,
    build: Build,
}

/// The same Download is the same function: a new run of the Tool makes a new
/// one.
impl PartialEq for PictureDownload {
    fn eq(&self, other: &Self) -> bool {
        self.label == other.label
            && self.filename == other.filename
            && Rc::ptr_eq(&self.build, &other.build)
    }
}

impl PictureDownload {
    /// A Download whose file `build` makes when the button is pressed.
    pub fn new<F, Fut>(label: &'static str, filename: impl Into<String>, build: F) -> Self
    where
        F: Fn() -> Fut + 'static,
        Fut: Future<Output = Result<PictureFile, String>> + 'static,
    {
        Self {
            label,
            filename: filename.into(),
            build: Rc::new(move || Box::pin(build())),
        }
    }

    /// Builds the file now. A press does it, and so does a Tool's test.
    pub fn file(&self) -> impl Future<Output = Result<PictureFile, String>> + use<> {
        (self.build)()
    }

    /// Builds the file and hands it to `save`, which says whether the browser
    /// took it. Either failing is [`Pressed::Failed`]: `main` shows one toast
    /// for both.
    pub(super) async fn press(&self, save: impl FnOnce(&[u8], &str, &str) -> bool) -> Pressed {
        let file = self
            .file()
            .await
            .inspect_err(|error| warn!("{} could not be built: {error}", self.filename));
        match file {
            Ok(file) if save(&file.bytes, &file.mime_type, &self.filename) => {
                Pressed::Saved(self.filename.clone())
            }
            _ => Pressed::Failed(self.filename.clone()),
        }
    }
}

/// What a press of a Download did, named for the file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Pressed {
    Saved(String),
    Failed(String),
}

/// What a Tool makes for an `image` output, `main`'s `GeneratorImage`: the
/// preview and the files to download.
#[derive(Clone, Default)]
pub struct Picture {
    /// What the preview shows, for a screen reader.
    pub alt: String,
    /// What the preview loads: a data URL. An empty one is no preview.
    pub src: String,
    /// One button each, in order; the first is the primary one.
    pub downloads: Vec<PictureDownload>,
}

/// An `image` output, `main`'s `kind: 'image'`: a labelled preview, with its
/// Downloads under it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ImageOutput {
    /// Names the output ("Preview").
    pub label: &'static str,
    /// The empty state, phrased as an instruction.
    pub placeholder: &'static str,
}

/// A `live` run with an `image` output and an option that is typed: Placeholder
/// Image.
pub type LiveTypedImageProps<O> = LiveProps<O, Picture, ImageOutput, DrawTypedOptions<O>>;
