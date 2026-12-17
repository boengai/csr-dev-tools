//! The bytes of a request and of a reply.
//!
//! A request:
//!
//! | bytes | what |
//! |---|---|
//! | 1 | `1`, remove the background |
//! | 2 | the model URL's length, little-endian |
//! | … | the model's URL, UTF-8 |
//! | 1 | the media type's length |
//! | … | the image's media type, UTF-8, such as `image/png` |
//! | … | the image file, to the end |
//!
//! A reply:
//!
//! | bytes | what |
//! |---|---|
//! | 1 | flags: bit 0, drop this worker ([`RECYCLE`]) |
//! | 4 | the width, little-endian |
//! | 4 | the height, little-endian |
//! | width × height × 4 | RGBA, the image's colours with the mask as alpha |

const REMOVE: u8 = 1;
/// The flag bit that asks the caller to drop the worker.
const RECYCLE: u8 = 1;
/// The bytes of a reply before its pixels.
pub(crate) const REPLY_HEADER: usize = 9;

/// A worker whose wasm memory is above this asks to be dropped: wasm memory
/// never shrinks, so a wide image would leave an idle worker holding it
/// (ADR-0033, tract amendment, "Port condition"). Ordinary photos stayed at or
/// under 261 MiB and a 3:1 image at 458 MiB; a 5:1 one took 649 MiB and the
/// widest input there is 768 MiB.
const RECYCLE_ABOVE: usize = 512 * 1024 * 1024;

/// What one request asks.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Request<'a> {
    pub model_url: &'a str,
    pub mime_type: &'a str,
    pub image: &'a [u8],
}

/// The request in `payload`, or `None` for bytes the layout does not describe.
pub(crate) fn parse(payload: &[u8]) -> Option<Request<'_>> {
    let (&[REMOVE, low, high], rest) = payload.split_first_chunk()? else {
        return None;
    };
    let (model_url, rest) = rest.split_at_checked(usize::from(u16::from_le_bytes([low, high])))?;
    let (&length, rest) = rest.split_first()?;
    let (mime_type, image) = rest.split_at_checked(usize::from(length))?;
    let model_url = std::str::from_utf8(model_url).ok()?;
    if model_url.is_empty() {
        return None;
    }
    Some(Request {
        model_url,
        mime_type: std::str::from_utf8(mime_type).ok()?,
        image,
    })
}

/// The start of a reply for a `width` × `height` image, from a worker whose
/// wasm memory is `memory` bytes.
pub(crate) fn reply_header(width: u32, height: u32, memory: usize) -> [u8; REPLY_HEADER] {
    let flags = if memory > RECYCLE_ABOVE { RECYCLE } else { 0 };
    let [w0, w1, w2, w3] = width.to_le_bytes();
    let [h0, h1, h2, h3] = height.to_le_bytes();
    [flags, w0, w1, w2, w3, h0, h1, h2, h3]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn payload(url: &str, mime: &str, image: &[u8]) -> Vec<u8> {
        let mut out = vec![REMOVE];
        out.extend(u16::try_from(url.len()).unwrap_or_default().to_le_bytes());
        out.extend(url.as_bytes());
        out.push(u8::try_from(mime.len()).unwrap_or_default());
        out.extend(mime.as_bytes());
        out.extend(image);
        out
    }

    #[test]
    fn a_request_is_the_url_the_type_and_the_rest_of_the_bytes() {
        let bytes = payload("/assets/model.onnx", "image/png", &[0, 1, 2]);
        assert_eq!(
            parse(&bytes),
            Some(Request {
                model_url: "/assets/model.onnx",
                mime_type: "image/png",
                image: &[0, 1, 2],
            })
        );
    }

    #[test]
    fn a_url_longer_than_255_bytes_keeps_its_length() {
        let url = format!("/{}", "a".repeat(300));
        let bytes = payload(&url, "", &[]);
        assert_eq!(parse(&bytes).map(|r| r.model_url.len()), Some(301));
    }

    #[test]
    fn an_empty_type_and_an_empty_image_are_the_decoders_to_refuse() {
        let bytes = payload("/m", "", &[]);
        let request = parse(&bytes);
        assert_eq!(request.map(|r| (r.mime_type, r.image)), Some(("", &[][..])));
    }

    #[test]
    fn bytes_that_are_not_a_request_are_refused() {
        let whole = payload("/m", "image/png", &[]);
        // Every cut short of the image.
        for length in 0..whole.len() {
            assert_eq!(parse(&whole[..length]), None, "{length}");
        }
        // Another operation, and a URL of nothing.
        let mut other = whole.clone();
        other[0] = 2;
        assert_eq!(parse(&other), None);
        assert_eq!(parse(&payload("", "image/png", &[1])), None);
        // Text that is not UTF-8.
        let mut bad_url = whole.clone();
        bad_url[3] = 0xff;
        assert_eq!(parse(&bad_url), None);
        let mut bad_type = whole;
        bad_type[6] = 0xff;
        assert_eq!(parse(&bad_type), None);
    }

    #[test]
    fn the_reply_starts_with_the_flags_and_the_size() {
        assert_eq!(reply_header(0x0102_0304, 5, 0), [0, 4, 3, 2, 1, 5, 0, 0, 0]);
    }

    #[test]
    fn memory_above_the_limit_asks_to_be_dropped() {
        assert_eq!(reply_header(1, 1, RECYCLE_ABOVE)[0], 0);
        assert_eq!(reply_header(1, 1, RECYCLE_ABOVE + 1)[0], RECYCLE);
    }
}
