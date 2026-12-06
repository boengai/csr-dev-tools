//! A PNG as pdf-lib embeds one: its pixels as 8-bit RGB, with a mask only when
//! a pixel is not opaque. A colour profile, a gamma and text are not read, and
//! a wrong checksum does not matter.

use std::io::Cursor;
use std::sync::Arc;

use krilla::image::{BitsPerComponent, CustomImage, Image, ImageColorspace};
use png::{ColorType, Decoder, Transformations};

use crate::Error;

/// The most pixels one PNG may have. Its pixels are held in the page's own
/// memory, which ends the page when it runs out, and a small file can declare
/// any size.
const MAX_PIXELS: u64 = 100_000_000;

/// What krilla is given of a decoded PNG.
#[derive(Clone, Hash)]
struct Pixels {
    size: (u32, u32),
    color: Arc<Vec<u8>>,
    alpha: Option<Arc<Vec<u8>>>,
}

impl CustomImage for Pixels {
    fn color_channel(&self) -> &[u8] {
        &self.color
    }

    fn alpha_channel(&self) -> Option<&[u8]> {
        self.alpha.as_ref().map(|alpha| alpha.as_slice())
    }

    fn bits_per_component(&self) -> BitsPerComponent {
        BitsPerComponent::Eight
    }

    fn size(&self) -> (u32, u32) {
        self.size
    }

    fn icc_profile(&self) -> Option<&[u8]> {
        None
    }

    fn color_space(&self) -> ImageColorspace {
        ImageColorspace::Rgb
    }
}

/// The image of a PNG of at most `room` pixels.
pub(crate) fn image(bytes: &[u8], room: u64) -> Result<Image, Error> {
    let pixels = decode(bytes, room)?;
    Image::from_custom(pixels, false).map_err(|_| Error::Failed)
}

fn decode(bytes: &[u8], room: u64) -> Result<Pixels, Error> {
    let mut decoder = Decoder::new(Cursor::new(bytes));
    decoder.set_transformations(Transformations::EXPAND.union(Transformations::STRIP_16));
    decoder.set_ignore_text_chunk(true);
    decoder.set_ignore_iccp_chunk(true);
    decoder.ignore_checksums(true);
    // The sides are judged first: the reader itself gives up on a header too
    // large for it, and says nothing of why.
    let header = decoder.read_header_info().map_err(|_| Error::Failed)?;
    let (width, height) = (header.width, header.height);
    let too_large = Error::TooLarge { width, height };
    let count = u64::from(width) * u64::from(height);
    if count > MAX_PIXELS {
        return Err(too_large);
    }
    if count > room {
        return Err(Error::TooLargeTogether);
    }
    let mut reader = decoder.read_info().map_err(|_| Error::Failed)?;
    let info = reader.info();
    let animation = info.animation_control();
    if animation.is_some_and(|animation| animation.num_frames > 1) {
        return Err(Error::Animated);
    }
    // With no control chunk before it, the first picture is not of the
    // animation: it stands in for readers that know none.
    let stand_in = animation.is_some() && info.frame_control().is_none();
    let length = reader.output_buffer_size().ok_or(too_large.clone())?;
    let mut samples = buffer(length).ok_or(too_large.clone())?;
    samples.resize(length, 0);
    reader.next_frame(&mut samples).map_err(|_| Error::Failed)?;
    if stand_in {
        // pdf-lib takes the animation's one frame. One that covers only a part
        // of the picture would have to be laid over a canvas, and is refused.
        let frame = reader.next_frame(&mut samples).map_err(|_| Error::Failed)?;
        if (frame.width, frame.height) != (width, height) {
            return Err(Error::Animated);
        }
    }
    let (color_type, _) = reader.output_color_type();
    split(&samples, color_type, (width, height)).ok_or(too_large)
}

/// An empty buffer with room for `length` bytes, or `None` when there is no
/// memory for it.
fn buffer(length: usize) -> Option<Vec<u8>> {
    let mut buffer = Vec::new();
    buffer.try_reserve_exact(length).ok()?;
    Some(buffer)
}

/// The 8-bit samples of `color_type` as RGB and, when a pixel is not opaque,
/// the mask. `None` when there is no memory for them.
fn split(samples: &[u8], color_type: ColorType, size: (u32, u32)) -> Option<Pixels> {
    let per_pixel = color_type.samples();
    let count = samples.len() / per_pixel;
    let mut color = buffer(count * 3)?;
    let grey = matches!(color_type, ColorType::Grayscale | ColorType::GrayscaleAlpha);
    for pixel in samples.chunks_exact(per_pixel) {
        if grey {
            color.extend([pixel[0]; 3]);
        } else {
            color.extend_from_slice(&pixel[..3]);
        }
    }
    let masked = matches!(color_type, ColorType::GrayscaleAlpha | ColorType::Rgba)
        && samples
            .chunks_exact(per_pixel)
            .any(|pixel| pixel[per_pixel - 1] != u8::MAX);
    let alpha = if masked {
        let mut alpha = buffer(count)?;
        alpha.extend(
            samples
                .chunks_exact(per_pixel)
                .map(|pixel| pixel[per_pixel - 1]),
        );
        Some(Arc::new(alpha))
    } else {
        None
    };
    Some(Pixels {
        size,
        color: Arc::new(color),
        alpha,
    })
}

#[cfg(test)]
mod tests;
