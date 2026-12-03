//! Placeholder Image Generator, `main`'s
//! `src/components/feature/image/PlaceholderImageGenerator.tsx`: a size, two
//! colours and some text, made into an image. The same options always give the
//! same image, so it runs live. The preview is the SVG as a data URL, and the
//! PNG is drawn on a canvas only when its Download is pressed. It saves the
//! boxes as they are held and never the image. What is typed waits for a pause
//! before the preview is made (`setOptionsDebounced`); a pick, a preset and the
//! colour picker are not typed, and make it at once.

mod draw;
mod options;
mod png;

use std::future::ready;

use logic_placeholder_image::{Fields, Placeholder, placeholder, svg_data_url};
use registry::{StorageKey, ToolKey};
use ui::entry::{Generator, ToolEntry, ToolView};
use ui::shells::generator::{
    ImageOutput, LiveTypedImageProps, Picture, PictureDownload, PictureFile,
};

use self::draw::draw;
use self::options::Options;

pub static ENTRY: ToolEntry<Generator> = ui::tool_entry!(
    PlaceholderImageGenerator,
    extern "placeholder_image_generator" fn PlaceholderImageGeneratorEntry() -> ToolView<Generator>
);

#[expect(non_snake_case, reason = "ADR-0035 §7 names the entry so")]
fn PlaceholderImageGeneratorEntry((): ()) -> ToolView<Generator> {
    ToolView::generator_live_typed_image(LiveTypedImageProps {
        title: ToolKey::PlaceholderImageGenerator.tool().name.to_owned(),
        description: Some(
            ToolKey::PlaceholderImageGenerator
                .tool()
                .description
                .to_owned(),
        ),
        trigger_label: "Generate",
        storage_key: StorageKey::PLACEHOLDER_IMAGE_GENERATOR,
        options: draw,
        generate: picture,
        output: ImageOutput {
            label: "Preview",
            placeholder: "Enter a width and height to preview the image",
        },
    })
}

/// The preview for the options, and the two files to download, which are made
/// when their buttons are pressed. A box that is wrong is an input error for
/// the status slot, and there is no preview.
fn picture(options: &Options) -> Result<Picture, String> {
    let image = placeholder(Fields {
        width: &options.width,
        height: &options.height,
        bg_color: &options.bg_color,
        text: &options.text,
        text_color: &options.text_color,
    })?;
    let stem = image.file_stem();
    // Written once: the preview is made from it, and so is the SVG download.
    let svg = image.svg();
    Ok(Picture {
        alt: image.alt(),
        src: svg_data_url(&svg),
        downloads: vec![png_download(&stem, image), svg_download(&stem, svg)],
    })
}

fn png_download(stem: &str, image: Placeholder) -> PictureDownload {
    PictureDownload::new("Download PNG", format!("{stem}.png"), move || {
        let image = image.clone();
        async move { png::draw(&image).await }
    })
}

fn svg_download(stem: &str, svg: String) -> PictureDownload {
    PictureDownload::new("Download SVG", format!("{stem}.svg"), move || {
        ready(Ok(PictureFile {
            mime_type: "image/svg+xml".to_owned(),
            bytes: svg.clone().into_bytes(),
        }))
    })
}

#[cfg(test)]
mod tests;
