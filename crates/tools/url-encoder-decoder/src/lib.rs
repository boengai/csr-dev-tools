//! URL Encoder/Decoder, `main`'s `src/components/feature/encoding/UrlEncoder.tsx`:
//! text percent-encoded as `encodeURIComponent` does, and decoded as
//! `decodeURIComponent` does. It saves its mode, and each mode's source.

use logic_url_codec::{decode_component, encode_component};
use registry::{StorageKey, ToolKey};
use ui::entry::{Codec, ToolEntry, ToolView};
use ui::shells::codec::{CodecMode, CodecProps};

pub static ENTRY: ToolEntry<Codec> = ui::tool_entry!(
    UrlEncoderDecoder,
    extern "url_encoder_decoder" fn UrlEncoderDecoderEntry() -> ToolView<Codec>
);

const MODES: &[CodecMode] = &[
    CodecMode {
        key: "encode",
        label: "URL Encode",
        source_label: "Source",
        source_placeholder: "hello world&foo=bar",
        result_label: "Result",
        result_placeholder: "Enter text to URL-encode it",
        source_key: Some(StorageKey::URL_ENCODER_ENCODE_SOURCE),
        convert: encode,
    },
    CodecMode {
        key: "decode",
        label: "URL Decode",
        source_label: "Source",
        source_placeholder: "hello%20world%26foo%3Dbar",
        result_label: "Result",
        result_placeholder: "Paste URL-encoded text to decode it",
        source_key: Some(StorageKey::URL_ENCODER_DECODE_SOURCE),
        convert: decode,
    },
];

#[expect(non_snake_case, reason = "ADR-0035 §7 names the entry so")]
fn UrlEncoderDecoderEntry((): ()) -> ToolView<Codec> {
    ToolView::codec(CodecProps {
        description: Some(ToolKey::UrlEncoderDecoder.tool().description),
        mode_key: StorageKey::URL_ENCODER_MODE,
        modes: MODES,
    })
}

/// `main` has a message for text `encodeURIComponent` rejects, a lone
/// surrogate. Text reaches Rust without one, so encoding does not fail.
#[expect(
    clippy::unnecessary_wraps,
    reason = "a mode's conversion is a function of this type"
)]
fn encode(source: &str) -> Result<String, String> {
    Ok(encode_component(source))
}

fn decode(source: &str) -> Result<String, String> {
    decode_component(source)
        .map_err(|_| "Enter a valid URL-encoded string (e.g., hello%20world)".to_owned())
}

#[cfg(test)]
mod tests;
