//! Streams that came out of the load empty, and whether the file holds them so.

use lopdf::encryption::EncryptionState;
use lopdf::{Document, Object, ObjectId, Stream};

const BLOCK: usize = 16;

/// Whether a stream that decrypted to empty is not shown empty in the file.
/// lopdf decrypts an AES stream cut to its initialization vector (or to
/// nothing) to empty content and says nothing, so the page would merge blank
/// as a success. It is as quiet when it leaves a stream empty because it never
/// read the data. Decryption keeps no record of what was read, so this
/// measures it, for each stream that came out empty, in the ciphertext copy.
///
/// An empty result is accepted only when the copy's parser read that same
/// object in its first pass, and the bytes it read look like what an encryptor
/// writes for no data:
///
/// - The first pass takes an integer `/Length` (direct, or a reference to an
///   integer it can resolve), checks that `endstream` follows (or recovers the
///   data from the object's boundary), and leaves `start_position` unset. That
///   reads the same bytes whether or not the file is being decrypted, as long
///   as the length doesn't depend on decrypting: a direct integer doesn't, nor
///   does a reference to an integer object outside an object stream. Any other
///   stream is read in a second pass, over a length the file may not hold, and
///   the decrypting load leaves it empty without a warning whatever it holds
///   (a real `/Length`, no `/Length`). So is one whose `/Length` reference
///   points into an encrypted object stream: the decrypting load unpacked it
///   (and may have recovered from a stale length), the copy can't. The two
///   disagree on where the data ends, so the copy's length proves nothing.
/// - For AES the data is an IV and a block of padding at least: a whole number
///   of blocks, 32 bytes or more. 16 bytes is an IV and no data. Nothing at all
///   is accepted for any method: `PDFBox` writes a new empty stream as `/Length 0`
///   with no IV and no padding, unencrypted, even in an AES file. Another method
///   (RC4, Identity) leaves a stream as long as it was, so an empty result is a
///   stream that has no data.
/// - The ciphertext it read decrypts to nothing too, on its own, with the
///   document's key (see [`decrypts_to_nothing`]). The decrypting load can read
///   fewer bytes than the copy of the same stream (a false `endstream` and
///   `endobj` inside the ciphertext), so no length measured in the copy proves
///   what the decrypting load decrypted. Skipped for no data at all.
///
/// Anything else is refused: a copy that doesn't load, an object missing from
/// it, a second-pass read. Refusing a file is the safe side of merging a blank
/// page.
pub(crate) fn has_unproven_empty_stream(bytes: &[u8], doc: &Document) -> bool {
    if doc.encryption_state.is_none() {
        return false;
    }
    let emptied: Vec<ObjectId> = doc
        .objects
        .iter()
        .filter_map(|(id, object)| Some((*id, object.as_stream().ok()?)))
        .filter(|(_, stream)| stream.content.is_empty())
        .map(|(id, _)| id)
        .collect();
    if emptied.is_empty() {
        return false;
    }
    let Some(raw) = load_as_ciphertext(bytes) else {
        return true;
    };
    let Some(state) = doc.encryption_state.as_ref() else {
        return false;
    };
    emptied.iter().any(|id| {
        raw.objects
            .get(id)
            .and_then(|object| object.as_stream().ok())
            .is_none_or(|stream| {
                let read_in_first_pass = stream.start_position.is_none();
                let length = stream.content.len();
                let whole_blocks = length > BLOCK && length % BLOCK == 0;
                !(read_in_first_pass
                    && (length == 0 || (whole_blocks && decrypts_to_nothing(*id, stream, state))))
            })
    })
}

/// Whether the ciphertext the file holds for a stream decrypts to no data. The
/// decrypting load and the copy don't always read the same bytes: lopdf cuts an
/// object it decrypts at the first `endobj` and takes the data from what is
/// left, so an `endstream` and `endobj` inside the ciphertext leave it only the
/// IV, while the copy reads the whole `/Length`. Lengths can't tell those
/// apart. Decrypting what the copy read, with the document's own key and
/// filter, can: it is empty only if the file holds an empty stream there (for
/// AES, a valid padding block and no data), and anything else, an error
/// included, is not proof.
fn decrypts_to_nothing(id: ObjectId, stream: &Stream, state: &EncryptionState) -> bool {
    let mut object = Object::Stream(stream.clone());
    lopdf::encryption::decrypt_object(state, id, &mut object).is_ok()
        && object
            .as_stream()
            .is_ok_and(|decrypted| decrypted.content.is_empty())
}

/// Loads the file as lopdf does, but with every stream's content left as it is
/// in the file. The parser then reads each stream's data exactly as it did for
/// the decrypting load: comments, generations, a `/Length` that is a reference,
/// its own recovery from a wrong or missing one.
///
/// Each `/Encrypt` name, in the trailer or in a cross-reference stream's
/// dictionary, is changed (see [`hide_encrypt_names`]), so lopdf finds no
/// encryption to apply. A copy changed anywhere else (inside a stream, a
/// string) changes no length, and the streams' bytes are taken from the copy
/// only after a check that they are the file's (see
/// [`take_back_clear_embedded_files`]).
///
/// This runs outside [`failures::watch`], which is for the load that decrypts.
/// `None` when the copy still loads as an encrypted file, or doesn't load.
///
/// [`failures::watch`]: crate::failures::watch
/// [`take_back_clear_embedded_files`]: crate::clear_files::take_back_clear_embedded_files
fn load_as_ciphertext(bytes: &[u8]) -> Option<Document> {
    load_hiding_encrypt_with(bytes, HIDDEN)
}

/// [`load_as_ciphertext`], with `mark` written over each `/Encrypt` name.
pub(crate) fn load_hiding_encrypt_with(bytes: &[u8], mark: u8) -> Option<Document> {
    let mut copy = bytes.to_vec();
    hide_encrypt_names(&mut copy, mark);
    let doc = Document::load_mem(&copy).ok()?;
    reads_as_ciphertext(&doc).then_some(doc)
}

/// What [`hide_encrypt_names`] writes over a name's first character.
pub(crate) const HIDDEN: u8 = b'_';

/// Whether a loaded document applied no decryption: no encryption state, and no
/// `/Encrypt` left in the trailer for it to read.
fn reads_as_ciphertext(doc: &Document) -> bool {
    doc.encryption_state.is_none() && !doc.trailer.has(b"Encrypt")
}

/// Overwrites the first character of every name that reads `Encrypt`, in
/// whatever spelling: lopdf reads `#xx` as the byte with that hex value, so
/// `/Encryp#74` is the same key. The new name is as long as the old one and is
/// not `Encrypt` (it starts with `mark`), so the offsets in the file stay right.
fn hide_encrypt_names(bytes: &mut [u8], mark: u8) {
    const ENCRYPT: &[u8] = b"Encrypt";
    let is_delimiter = |byte: u8| byte.is_ascii_whitespace() || b"\0()<>[]{}/%".contains(&byte);
    let mut at = 0;
    while at < bytes.len() {
        if bytes[at] != b'/' {
            at += 1;
            continue;
        }
        let start = at + 1;
        let end = bytes[start..]
            .iter()
            .position(|byte| is_delimiter(*byte))
            .map_or(bytes.len(), |length| start + length);
        if decoded_name(&bytes[start..end]) == ENCRYPT {
            bytes[start] = mark;
        }
        at = end.max(start);
    }
}

/// The bytes a raw name stands for, with each `#xx` replaced by its byte.
fn decoded_name(raw: &[u8]) -> Vec<u8> {
    let hex = |byte: u8| char::from(byte).to_digit(16);
    let mut name = Vec::new();
    let mut rest = raw;
    while let Some((&byte, tail)) = rest.split_first() {
        let escaped = match tail {
            [high, low, after @ ..] if byte == b'#' => hex(*high)
                .zip(hex(*low))
                .and_then(|(high, low)| Some((u8::try_from(high * 16 + low).ok()?, after))),
            _ => None,
        };
        let (value, after) = escaped.unwrap_or((byte, tail));
        name.push(value);
        rest = after;
    }
    name
}

#[cfg(test)]
mod tests;
