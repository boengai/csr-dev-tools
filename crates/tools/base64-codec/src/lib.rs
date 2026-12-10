//! Base64 Codec, `main`'s `src/components/feature/encoding/EncodingBase64.tsx`:
//! text encoded as Base64 from its UTF-8 bytes, and Base64 decoded back to
//! text. It saves its mode, and each mode's source.

use logic_base64_codec::{decode, encode, is_valid};
use registry::{StorageKey, ToolKey};
use ui::entry::{Codec, ToolEntry, ToolView};
use ui::shells::codec::{CodecMode, CodecProps};

pub static ENTRY: ToolEntry<Codec> = ui::tool_entry!(
    Base64Codec,
    extern "base64_codec" fn Base64CodecEntry() -> ToolView<Codec>
);

const MODES: &[CodecMode] = &[
    CodecMode {
        key: "encode",
        label: "Base64 Encode",
        source_label: "Source",
        source_placeholder: "Hello, World!",
        result_label: "Result",
        result_placeholder: "Enter text to encode it as Base64",
        source_key: Some(StorageKey::BASE64_ENCODE_SOURCE),
        convert: encode_text,
    },
    CodecMode {
        key: "decode",
        label: "Base64 Decode",
        source_label: "Source",
        source_placeholder: "SGVsbG8sIFdvcmxkIQ==",
        result_label: "Result",
        result_placeholder: "Paste Base64 to decode it",
        source_key: Some(StorageKey::BASE64_DECODE_SOURCE),
        convert: decode_text,
    },
];

#[expect(non_snake_case, reason = "ADR-0035 §7 names the entry so")]
pub fn Base64CodecEntry((): ()) -> ToolView<Codec> {
    ToolView::codec(CodecProps {
        description: Some(ToolKey::Base64Codec.tool().description),
        mode_key: StorageKey::BASE64_MODE,
        modes: MODES,
    })
}

/// `main` has a message for text `TextEncoder` and `btoa` reject, a lone
/// surrogate. Text reaches Rust without one, so encoding does not fail.
#[expect(
    clippy::unnecessary_wraps,
    reason = "a mode's conversion is a function of this type"
)]
fn encode_text(source: &str) -> Result<String, String> {
    Ok(encode(source))
}

/// `main` checks the source with `isValidBase64` first, so a space or a line
/// break in it is rejected, though `atob` alone would drop it.
fn decode_text(source: &str) -> Result<String, String> {
    if !is_valid(source) {
        return Err("Enter a valid Base64 string (e.g., SGVsbG8=)".to_owned());
    }
    decode(source).map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests;
