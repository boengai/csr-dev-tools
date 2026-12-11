//! The embedded files `/EFF` leaves clear, taken from the file itself.

use std::collections::BTreeSet;

use lopdf::{Dictionary, Document, Object, ObjectId, Stream};

use crate::DecryptError;
use crate::empty_streams::{HIDDEN, load_hiding_encrypt_with};
use crate::failures;

/// What the second copy of the file writes over each `/Encrypt` name: another
/// mark than the first's, so a name inside an attachment shows in the difference.
const SECOND_MARK: u8 = b'~';

/// Puts back the bytes of the embedded files `/EFF` leaves clear. lopdf ran the
/// `/StmF` default over them, scrambling, emptying or (for AES) failing to
/// decrypt them, and says nothing sure about which. The file itself holds the
/// right bytes: the copy of it that [`load_hiding_encrypt_with`] reads, whose
/// streams are as they are in the file. Nothing is put back unless all of this
/// holds, for each stream, and the file is refused otherwise:
///
/// - Two copies, with different marks over their `/Encrypt` names, read the
///   same bytes. A name inside the data (an embedded PDF) would change them.
/// - The first pass of the parser read it (see [`has_unproven_empty_stream`]),
///   by its `/Length`: no recovery from a wrong one, as the parser logs.
/// - It is the same object: the same number and generation, as a stream, with
///   the dictionary the decrypting load holds, once the strings in the copy's
///   dictionary are decrypted. A dictionary string that can't be decrypted
///   refuses the file, as it did before.
/// - The decrypting load did not read more bytes than the copy.
///
/// A stream lopdf could not decrypt is one of these, and its failure is no
/// longer one for the file (see [`failures::Report::failed_only_in`]).
///
/// [`has_unproven_empty_stream`]: crate::empty_streams::has_unproven_empty_stream
pub(crate) fn take_back_clear_embedded_files(
    bytes: &[u8],
    doc: &mut Document,
    ids: &BTreeSet<ObjectId>,
) -> Result<(), DecryptError> {
    if ids.is_empty() {
        return Ok(());
    }
    let refused = DecryptError::DecryptionFailed;
    // One copy of the file at a time: each is dropped once its streams are out.
    let (Some(first), Some(second)) = (
        streams_as_in_the_file(bytes, HIDDEN, ids),
        streams_as_in_the_file(bytes, SECOND_MARK, ids),
    ) else {
        return Err(refused);
    };
    let state = doc
        .encryption_state
        .as_ref()
        .ok_or(DecryptError::DecryptionFailed)?;
    let without_length = |dict: &Dictionary| {
        let mut dict = dict.clone();
        dict.remove(b"Length");
        dict
    };
    let mut clear = Vec::new();
    for ((id, copy), again) in ids.iter().zip(first).zip(second) {
        let Some(Object::Stream(loaded)) = doc.objects.get(id) else {
            return Err(refused);
        };
        if copy.content != again.content || loaded.content.len() > copy.content.len() {
            return Err(refused);
        }
        let mut dict = Object::Dictionary(copy.dict);
        lopdf::encryption::decrypt_object(state, *id, &mut dict)
            .map_err(|_| DecryptError::DecryptionFailed)?;
        let Object::Dictionary(dict) = dict else {
            return Err(refused);
        };
        if without_length(&dict) != without_length(&loaded.dict) {
            return Err(refused);
        }
        clear.push((*id, dict, copy.content));
    }
    for (id, dict, content) in clear {
        let Some(Object::Stream(stream)) = doc.objects.get_mut(&id) else {
            return Err(refused);
        };
        stream.dict = dict;
        stream.set_content(content);
    }
    Ok(())
}

/// These streams as the file holds them, in the order of `ids`, from a copy
/// with `mark` over its `/Encrypt` names. `None` when the parser did not read
/// one in its first pass, or recovered any stream's data from a wrong length.
fn streams_as_in_the_file(bytes: &[u8], mark: u8, ids: &BTreeSet<ObjectId>) -> Option<Vec<Stream>> {
    let (copy, read) = failures::watch(|| load_hiding_encrypt_with(bytes, mark));
    let mut copy = copy?;
    if read.recovered_length() {
        return None;
    }
    ids.iter()
        .map(|id| match copy.objects.remove(id)? {
            Object::Stream(stream) if stream.start_position.is_none() => Some(stream),
            _ => None,
        })
        .collect()
}

#[cfg(test)]
mod tests;
