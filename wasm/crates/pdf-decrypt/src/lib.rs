mod failures;

use std::collections::{BTreeSet, HashSet};

use lopdf::encryption::EncryptionState;
use lopdf::xref::{XrefEntry, XrefRecovery};
use lopdf::{Dictionary, Document, Object, ObjectId, ObjectStream, Stream};
use wasm_bindgen::prelude::*;

/// Why a PDF could not be turned into an unencrypted one.
#[derive(Debug, PartialEq, Eq)]
pub enum DecryptError {
    /// The bytes are not a PDF lopdf can read, or it could not write them back.
    Unreadable,
    /// The file is encrypted and the empty password does not open it.
    PasswordRequired,
    /// lopdf would decrypt a stream with the document default instead of its
    /// own crypt filter, so it would come out scrambled or still encrypted.
    UnsupportedCryptFilter,
    /// lopdf could not decrypt part of the file, and left it encrypted.
    DecryptionFailed,
}

impl DecryptError {
    fn message(&self) -> &'static str {
        match self {
            DecryptError::Unreadable => "not a readable PDF",
            DecryptError::PasswordRequired => "the PDF needs a password",
            DecryptError::UnsupportedCryptFilter => {
                "the PDF uses encryption this tool can't remove"
            }
            DecryptError::DecryptionFailed => "part of the PDF could not be decrypted",
        }
    }
}

/// Rewrite a PDF without its encryption.
///
/// lopdf decrypts with the empty user password while it loads, which covers
/// the common "owner password only" files. A file that needs a real user
/// password stays encrypted after the load and is reported, never written out.
///
/// lopdf reads a stream's own `/Crypt` filter only from a direct `/DecodeParms`
/// dictionary. Given any other form, or none, it decrypts the stream with the
/// document default, which scrambles a stream meant for another filter (a
/// clear `/Identity` one, say). Such a file is reported, not written out.
/// So is one with an embedded file lopdf would decrypt against its `/EFF`
/// filter, and one with a stream or string lopdf could not decrypt, which it
/// keeps as it was. And one cut to an AES initialization vector with no data,
/// which lopdf decrypts to empty content without a warning. And one whose page
/// points at content lopdf dropped, which a cut stream can cause too.
pub fn decrypt(bytes: &[u8]) -> Result<Vec<u8>, DecryptError> {
    let (loaded, all_decrypted) = failures::watch(|| Document::load_mem(bytes));
    let doc = loaded.map_err(|_| DecryptError::Unreadable)?;
    if doc.is_encrypted() {
        return Err(DecryptError::PasswordRequired);
    }
    if doc.encryption_state.is_some() && !all_decrypted {
        return Err(DecryptError::DecryptionFailed);
    }
    let dictionary = encryption_dictionary(bytes, &doc);
    let none_filters = none_filters(dictionary.as_ref());
    if ran_a_default_filter_as_rc4(&doc)
        || has_object_stream_lopdf_cannot_unpack(&doc)
        || has_stream_decrypted_with_wrong_filter(&doc, &none_filters)
        || has_embedded_file_decrypted_with_wrong_filter(&doc, dictionary.as_ref(), &none_filters)
    {
        return Err(DecryptError::UnsupportedCryptFilter);
    }
    if has_unproven_empty_stream(bytes, &doc)
        || (doc.encryption_state.is_some() && has_page_content_missing(&doc))
    {
        return Err(DecryptError::DecryptionFailed);
    }
    write_decrypted(doc)
}

/// Writes a document lopdf decrypted as it loaded. Each stream's `/Crypt`
/// stage goes too: lopdf has applied it, and the output has no `/Encrypt`
/// to define the filter it names.
fn write_decrypted(mut doc: Document) -> Result<Vec<u8>, DecryptError> {
    if doc.encryption_state.is_some() {
        for object in doc.objects.values_mut() {
            if let Object::Stream(stream) = object {
                remove_crypt_stage(&mut stream.dict);
            }
        }
    }
    doc.trailer.remove(b"Encrypt");
    let mut out = Vec::new();
    doc.save_to(&mut out)
        .map_err(|_| DecryptError::Unreadable)?;
    Ok(out)
}

fn is_crypt(filter: &Object) -> bool {
    filter.as_name().is_ok_and(|name| name == b"Crypt")
}

/// Removes `/Crypt` from a stream's filters, with the parameters it had.
fn remove_crypt_stage(dict: &mut Dictionary) {
    let mut filters = match dict.get(b"Filter") {
        Ok(Object::Array(filters)) => filters.clone(),
        Ok(filter) if is_crypt(filter) => vec![filter.clone()],
        _ => return,
    };
    let Some(index) = filters.iter().position(is_crypt) else {
        return;
    };
    filters.remove(index);
    match dict.get(b"DecodeParms") {
        Ok(Object::Array(params)) => {
            let mut params = params.clone();
            if index < params.len() {
                params.remove(index);
            }
            if params.iter().all(|p| matches!(p, Object::Null)) {
                dict.remove(b"DecodeParms");
            } else {
                dict.set("DecodeParms", Object::Array(params));
            }
        }
        // lopdf read a dictionary as the crypt filter's.
        Ok(Object::Dictionary(_)) => {
            dict.remove(b"DecodeParms");
        }
        _ => {}
    }
    if filters.is_empty() {
        dict.remove(b"Filter");
    } else {
        dict.set("Filter", Object::Array(filters));
    }
}

const IDENTITY: &[u8] = b"Identity";

/// The `/CF` filters of method `/None`, which leaves a stream's bytes as they
/// are (pdf.js reads them clear). lopdf leaves them out of its filter table.
fn none_filters(dictionary: Option<&Dictionary>) -> BTreeSet<Vec<u8>> {
    let Some(Ok(filters)) = dictionary.map(|dict| dict.get(b"CF").and_then(Object::as_dict)) else {
        return BTreeSet::new();
    };
    filters
        .iter()
        .filter(|(_, filter)| {
            filter.as_dict().is_ok_and(|filter| {
                (filter.get(b"Type").is_err() || filter.has_type(b"CryptFilter"))
                    && filter
                        .get(b"CFM")
                        .and_then(Object::as_name)
                        .is_ok_and(|method| method == b"None")
            })
        })
        .map(|(name, _)| name.clone())
        .collect()
}

/// Reads the encryption dictionary from the file again: lopdf drops it as it
/// loads. Its only public parser for a bare object is the object stream's, so
/// the object's text goes through that. `None` for a dictionary written in the
/// trailer itself, which has no object id.
fn encryption_dictionary(bytes: &[u8], doc: &Document) -> Option<Dictionary> {
    let (id, _) = doc.encryption_state.as_ref()?.encrypt_object_id()?;
    let XrefEntry::Normal { offset, .. } = *doc.reference_table.entries.get(&id)? else {
        return None;
    };
    // As in lopdf, offsets count from the header.
    let header = find(bytes, b"%PDF-").unwrap_or(0);
    let object = bytes.get(header + offset as usize..)?;
    let body = &object[find(object, b"obj")? + 3..];
    let body = &body[..find(body, b"endobj")?];

    let index = format!("{id} 0 ");
    let mut dict = Dictionary::new();
    dict.set("N", 1);
    dict.set("First", index.len() as i64);
    let wrapped = Stream::new(dict, [index.as_bytes(), body].concat());
    let mut objects = ObjectStream::new(&wrapped).ok()?.objects;
    match objects.remove(&(id, 0))? {
        Object::Dictionary(dict) => Some(dict),
        _ => None,
    }
}

fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack
        .windows(needle.len())
        .position(|window| window == needle)
}

/// Whether lopdf ran a default filter (`/StmF` or `/StrF`) it has no entry
/// for over any stream or string. It runs such a filter as RC4. A `/CFM /None`
/// one is such a filter, so it scrambles what was clear. pdf.js reads that, or
/// an undeclared one, as clear. A default nothing takes does no harm: that
/// includes a string default when every string is inside an object stream.
fn ran_a_default_filter_as_rc4(doc: &Document) -> bool {
    let Some(state) = doc.encryption_state.as_ref() else {
        return false;
    };
    // Crypt filters came with V4. An empty name is the Identity default.
    if state.version() < 4 {
        return false;
    }
    let lacks_entry = |name: &[u8]| !name.is_empty() && filter_method(state, name).is_none();
    let rebuilt = doc.xref_recovery == Some(XrefRecovery::Reconstructed);
    // Object streams count: lopdf unpacks their objects from what comes out.
    (lacks_entry(state.default_stream_filter())
        && doc
            .objects
            .values()
            .filter_map(|object| object.as_stream().ok())
            .any(|stream| takes_default_stream_filter(stream, state)))
        || (lacks_entry(state.default_string_filter())
            && doc
                .objects
                .iter()
                // lopdf decrypts an object stream's content with `/StmF` and
                // unpacks its objects from that: it runs no string filter
                // over them. With a table lopdf rebuilt, which can miss
                // compressed entries, any object may have been unpacked, so
                // every one counts.
                .filter(|(id, _)| rebuilt || !is_compressed(doc, id.0))
                .map(|(_, object)| object)
                .filter(|object| {
                    object
                        .as_stream()
                        .map_or(true, |stream| lopdf_decrypts(stream, state))
                })
                .any(has_string))
}

/// Whether the cross-reference table puts this object in an object stream.
fn is_compressed(doc: &Document, number: u32) -> bool {
    matches!(
        doc.reference_table.entries.get(&number),
        Some(XrefEntry::Compressed { .. })
    )
}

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
///   is accepted for any method: PDFBox writes a new empty stream as `/Length 0`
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
fn has_unproven_empty_stream(bytes: &[u8], doc: &Document) -> bool {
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
                let whole_blocks = length >= 2 * BLOCK && length % BLOCK == 0;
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

/// Whether a page's `/Contents` is not made of streams the document holds: a
/// reference to a stream, or an array of them (directly, or as a reference to
/// the array). lopdf drops a stream it can't read as one (an IV holding
/// `endobj` ends the object there), and may keep only its dictionary (an
/// `endobj` in a comment before `stream` does that). The page would merge
/// blank, with nothing to measure. Anything else in `/Contents` is not a
/// stream either, and is refused. A page with no `/Contents` (or a null one, or
/// a reference to a null object) is just empty, and so is a null array entry. Only an encrypted file is checked: a plain one is written as it
/// was read.
fn has_page_content_missing(doc: &Document) -> bool {
    page_content_missing(doc, &mut 0)
}

/// [`has_page_content_missing`], counting in `inspected` each `/Contents` entry
/// it looks at, so a test can bound the work.
fn page_content_missing(doc: &Document, inspected: &mut usize) -> bool {
    // A stream, or a null: an object the file holds as `null` is no content, as
    // a direct one is. An object the document doesn't hold may be a stream
    // lopdf dropped.
    let is_not_content = |object: &Object| match object {
        Object::Null => false,
        Object::Reference(id) => {
            !matches!(doc.objects.get(id), Some(Object::Stream(_) | Object::Null))
        }
        _ => true,
    };
    // Pages often share one array. Each is checked once, whatever the page.
    let mut checked_arrays = HashSet::new();
    let array_has_other = |items: &[Object], inspected: &mut usize| {
        *inspected += items.len();
        items.iter().any(is_not_content)
    };
    doc.get_pages().values().any(|page| {
        let Some(contents) = doc
            .get_dictionary(*page)
            .ok()
            .and_then(|dict| dict.get(b"Contents").ok())
        else {
            return false;
        };
        match contents {
            Object::Null => false,
            Object::Array(items) => array_has_other(items, inspected),
            Object::Reference(id) => match doc.objects.get(id) {
                Some(Object::Stream(_) | Object::Null) => false,
                // Only a clean array is remembered: a bad one ends the check.
                Some(Object::Array(items)) => {
                    !checked_arrays.contains(id) && {
                        let bad = array_has_other(items, inspected);
                        if !bad {
                            checked_arrays.insert(*id);
                        }
                        bad
                    }
                }
                _ => true,
            },
            _ => true,
        }
    })
}

/// Loads the file as lopdf does, but with every stream's content left as it is
/// in the file. The parser then reads each stream's data exactly as it did for
/// the decrypting load: comments, generations, a `/Length` that is a reference,
/// its own recovery from a wrong or missing one.
///
/// Each `/Encrypt` name, in the trailer or in a cross-reference stream's
/// dictionary, is changed (see [`hide_encrypt_names`]), so lopdf finds no
/// encryption to apply. A copy changed anywhere else (inside a stream, a
/// string) is no matter: only the lengths of the streams are read from it, and
/// they don't change.
///
/// This runs outside [`failures::watch`], which is for the load that decrypts.
/// `None` when the copy still loads as an encrypted file, or doesn't load.
fn load_as_ciphertext(bytes: &[u8]) -> Option<Document> {
    let mut copy = bytes.to_vec();
    hide_encrypt_names(&mut copy);
    let doc = Document::load_mem(&copy).ok()?;
    (doc.encryption_state.is_none() && !doc.trailer.has(b"Encrypt")).then_some(doc)
}

/// Overwrites the first character of every name that reads `Encrypt`, in
/// whatever spelling: lopdf reads `#xx` as the byte with that hex value, so
/// `/Encryp#74` is the same key. The new name is as long as the old one and is
/// not `Encrypt`, so the offsets in the file stay right.
fn hide_encrypt_names(bytes: &mut [u8]) {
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
            bytes[start] = b'_';
        }
        at = end.max(start);
    }
}

/// The bytes a raw name stands for, with each `#xx` replaced by its byte.
fn decoded_name(raw: &[u8]) -> Vec<u8> {
    let hex = |byte: u8| (byte as char).to_digit(16);
    let mut name = Vec::new();
    let mut rest = raw;
    while let Some((&byte, tail)) = rest.split_first() {
        match (byte, tail) {
            (b'#', [high, low, after @ ..]) if hex(*high).is_some() && hex(*low).is_some() => {
                name.push((hex(*high).unwrap() * 16 + hex(*low).unwrap()) as u8);
                rest = after;
            }
            _ => {
                name.push(byte);
                rest = tail;
            }
        }
    }
    name
}

/// Whether lopdf decrypted an embedded file with another method than `/EFF`
/// asks for. lopdf never reads `/EFF`: it runs the `/StmF` default on an
/// embedded file with no `/Crypt` filter of its own, which scrambles or empties
/// a clear one. pdf.js applies `/EFF` to a `/Type /EmbeddedFile` stream.
/// Reported too when the dictionary can't be read, so `/EFF` is unknown.
fn has_embedded_file_decrypted_with_wrong_filter(
    doc: &Document,
    dictionary: Option<&Dictionary>,
    none_filters: &BTreeSet<Vec<u8>>,
) -> bool {
    let Some(state) = doc.encryption_state.as_ref() else {
        return false;
    };
    // Crypt filters came with V4.
    let takes_eff = state.version() >= 4
        && doc
            .objects
            .values()
            .filter_map(|object| object.as_stream().ok())
            .any(|stream| {
                is_embedded_file(doc, &stream.dict)
                    && !stream
                        .filters()
                        .is_ok_and(|filters| filters.contains(&&b"Crypt"[..]))
            });
    if !takes_eff {
        return false;
    }
    let Some(dictionary) = dictionary else {
        return true;
    };
    let own = match dictionary.get(b"EFF") {
        // Without it, embedded files take the `/StmF` default, as in lopdf.
        Err(_) | Ok(Object::Null) => return false,
        Ok(Object::Name(name)) => method_of(state, none_filters, name),
        Ok(_) => None,
    };
    own.is_none() || own != default_stream_method(state)
}

/// Whether the stream is `/Type /EmbeddedFile`, with `/Type` direct or a
/// reference to the name.
fn is_embedded_file(doc: &Document, dict: &Dictionary) -> bool {
    dict.get(b"Type")
        .and_then(|kind| doc.dereference(kind))
        .is_ok_and(|(_, kind)| matches!(kind, Object::Name(name) if name == b"EmbeddedFile"))
}

/// Whether lopdf decrypts this stream with the `/StmF` default: it does unless
/// the stream has `/Crypt` with a direct `/DecodeParms` dictionary.
fn takes_default_stream_filter(stream: &Stream, state: &EncryptionState) -> bool {
    let has_crypt = stream
        .filters()
        .is_ok_and(|filters| filters.contains(&&b"Crypt"[..]));
    let has_params = stream
        .dict
        .get(b"DecodeParms")
        .is_ok_and(|params| params.as_dict().is_ok());
    lopdf_decrypts(stream, state) && !(has_crypt && has_params)
}

/// Whether the object is or holds a string. This counts a few lopdf leaves
/// alone (one read from an object stream, say), which only refuses more.
fn has_string(object: &Object) -> bool {
    match object {
        Object::String(..) => true,
        Object::Array(objects) => objects.iter().any(has_string),
        Object::Dictionary(dict) => dict.iter().any(|(_, value)| has_string(value)),
        Object::Stream(stream) => stream.dict.iter().any(|(_, value)| has_string(value)),
        _ => false,
    }
}

/// Whether lopdf decrypted any stream with a crypt filter other than its own.
/// A file that was not encrypted was not decrypted, so nothing changed.
/// Object streams are never written (lopdf saves their objects one by one).
fn has_stream_decrypted_with_wrong_filter(
    doc: &Document,
    none_filters: &BTreeSet<Vec<u8>>,
) -> bool {
    let Some(state) = doc.encryption_state.as_ref() else {
        return false;
    };
    doc.objects
        .values()
        .filter_map(|object| object.as_stream().ok())
        .filter(|stream| !stream.dict.has_type(b"ObjStm"))
        .any(|stream| decrypted_with_wrong_filter(stream, state, none_filters))
}

/// Whether an object stream the file still uses has a `/Crypt` filter. lopdf
/// can't decode that filter, so it couldn't unpack the stream, and the objects
/// in it are lost. One an incremental save superseded holds nothing current,
/// but a table lopdf rebuilt can miss compressed entries, so then every
/// object stream counts.
fn has_object_stream_lopdf_cannot_unpack(doc: &Document) -> bool {
    let rebuilt = doc.xref_recovery == Some(XrefRecovery::Reconstructed);
    let in_use: BTreeSet<u32> = doc
        .reference_table
        .entries
        .values()
        .filter_map(|entry| match entry {
            XrefEntry::Compressed { container, .. } => Some(*container),
            _ => None,
        })
        .collect();
    doc.objects
        .iter()
        .filter(|((id, _), _)| rebuilt || in_use.contains(id))
        .filter_map(|(_, object)| object.as_stream().ok())
        .filter(|stream| stream.dict.has_type(b"ObjStm"))
        .any(|stream| {
            stream
                .filters()
                .is_ok_and(|filters| filters.contains(&&b"Crypt"[..]))
        })
}

/// lopdf leaves a cross-reference stream as it is, and a metadata stream
/// too when the file keeps its metadata clear (`/EncryptMetadata false`).
fn lopdf_decrypts(stream: &Stream, state: &EncryptionState) -> bool {
    !stream.dict.has_type(b"XRef")
        && (state.encrypt_metadata() || !stream.dict.has_type(b"Metadata"))
}

/// What a crypt filter a stream names does to the bytes: its method (`/CFM`,
/// Identity when absent). Filters with one method give the same bytes, since
/// all use the file key. `None` for a name missing from `/CF`, the empty
/// name included: only an empty default means Identity.
fn filter_method<'a>(state: &'a EncryptionState, name: &[u8]) -> Option<&'a [u8]> {
    if name == IDENTITY {
        return Some(IDENTITY);
    }
    state
        .crypt_filters()
        .get(name)
        .map(|filter| filter.method())
}

/// The method lopdf applies to a stream whose own filter it does not read:
/// the document default's, Identity when it is empty. `None` when no stream
/// can name it (RC4 below V4, or a default missing from `/CF`, which lopdf
/// runs as RC4).
fn default_stream_method(state: &EncryptionState) -> Option<&[u8]> {
    if state.version() < 4 {
        return None;
    }
    let name = state.default_stream_filter();
    if name.is_empty() {
        return Some(IDENTITY);
    }
    filter_method(state, name)
}

/// [`filter_method`], with a `/None` filter as Identity: what a filter named
/// by the file asks for, not what lopdf applies as a default.
fn method_of<'a>(
    state: &'a EncryptionState,
    none_filters: &BTreeSet<Vec<u8>>,
    name: &[u8],
) -> Option<&'a [u8]> {
    if none_filters.contains(name) {
        return Some(IDENTITY);
    }
    filter_method(state, name)
}

/// The method a `/Crypt` parameter dictionary asks for: Identity when it
/// names none (a null entry is an absent one) or names a `/None` filter.
/// `None` for an indirect name, which is not followed.
fn named_method<'a>(
    state: &'a EncryptionState,
    none_filters: &BTreeSet<Vec<u8>>,
    params: &Dictionary,
) -> Option<&'a [u8]> {
    match params.get(b"Name") {
        Err(_) | Ok(Object::Null) => Some(IDENTITY),
        Ok(Object::Name(name)) => method_of(state, none_filters, name),
        Ok(_) => None,
    }
}

/// Whether lopdf left this stream decrypted with another method than its
/// `/Crypt` filter asks for (or one this can't resolve, as a reference).
fn decrypted_with_wrong_filter(
    stream: &Stream,
    state: &EncryptionState,
    none_filters: &BTreeSet<Vec<u8>>,
) -> bool {
    let Ok(filters) = stream.filters() else {
        return false;
    };
    let Some(index) = filters.iter().position(|name| *name == b"Crypt") else {
        return false;
    };
    let decrypts = lopdf_decrypts(stream, state);
    let own = match stream.dict.get(b"DecodeParms") {
        // The form lopdf reads, on a stream it decrypts, unless the name is
        // indirect: lopdf reads that as Identity.
        Ok(Object::Dictionary(params)) if decrypts => {
            return named_method(state, none_filters, params).is_none();
        }
        Ok(Object::Dictionary(params)) => named_method(state, none_filters, params),
        // No parameters for the crypt filter (or null ones) means Identity.
        Err(_) | Ok(Object::Null) => Some(IDENTITY),
        Ok(Object::Array(params)) => match params.get(index) {
            None | Some(Object::Null) => Some(IDENTITY),
            Some(Object::Dictionary(params)) => named_method(state, none_filters, params),
            Some(_) => None,
        },
        Ok(_) => None,
    };
    // A stream lopdf skips keeps its bytes, as Identity would.
    let applied = if decrypts {
        default_stream_method(state)
    } else {
        Some(IDENTITY)
    };
    own.is_none() || own != applied
}

/// Rewrite a PDF without its encryption. Throws when the file is unreadable,
/// needs a password, has a stream lopdf would decrypt with the wrong filter (an
/// embedded file under `/EFF` included), or has content it could not decrypt.
#[wasm_bindgen]
pub fn decrypt_pdf(bytes: &[u8]) -> Result<Vec<u8>, JsError> {
    decrypt(bytes).map_err(|e| JsError::new(e.message()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use lopdf::encryption::crypt_filters::{CryptFilter, IdentityCryptFilter, Rc4CryptFilter};
    use lopdf::{EncryptionVersion, Permissions};
    use std::sync::Arc;

    const PLAIN: &[u8] = include_bytes!("../../../../src/test/fixtures/pdf/plain.pdf");
    const RC4_128: &[u8] = include_bytes!("../../../../src/test/fixtures/pdf/rc4-128.pdf");
    const AES_128: &[u8] = include_bytes!("../../../../src/test/fixtures/pdf/aes-128.pdf");
    const AES_256: &[u8] = include_bytes!("../../../../src/test/fixtures/pdf/aes-256-objstm.pdf");
    const LOCKED: &[u8] = include_bytes!("../../../../src/test/fixtures/pdf/locked.pdf");

    /// [`decrypted_with_wrong_filter`] in a file with no `/None` filter.
    fn flagged(stream: &Stream, state: &EncryptionState) -> bool {
        decrypted_with_wrong_filter(stream, state, &BTreeSet::new())
    }

    fn has_flagged_stream(doc: &Document) -> bool {
        has_stream_decrypted_with_wrong_filter(doc, &BTreeSet::new())
    }

    /// The decoded content stream of page 1, as text.
    fn page_one_content(pdf: &[u8]) -> String {
        let doc = Document::load_mem(pdf).unwrap();
        let page = *doc.get_pages().get(&1).unwrap();
        String::from_utf8_lossy(&doc.get_page_content(page)).into_owned()
    }

    /// Whether the raw bytes name an encryption dictionary. lopdf drops the
    /// trailer entry as it loads, so this reads the file itself.
    fn has_encrypt(pdf: &[u8]) -> bool {
        pdf.windows(8).any(|w| w == b"/Encrypt")
    }

    #[test]
    fn decrypts_every_empty_password_scheme() {
        let expected = page_one_content(PLAIN);
        assert!(expected.contains("Tj"), "fixture page 1 should draw text");
        for (name, bytes) in [
            ("rc4-128", RC4_128),
            ("aes-128", AES_128),
            ("aes-256", AES_256),
        ] {
            assert!(has_encrypt(bytes), "{name} fixture should be encrypted");
            let out = decrypt(bytes).unwrap();
            assert!(!has_encrypt(&out), "{name} output should carry no /Encrypt");
            assert_eq!(page_one_content(&out), expected, "{name}");
        }
    }

    #[test]
    fn leaves_a_plain_pdf_readable() {
        let out = decrypt(PLAIN).unwrap();
        assert_eq!(page_one_content(&out), page_one_content(PLAIN));
    }

    #[test]
    fn reports_a_file_that_needs_a_password() {
        assert_eq!(decrypt(LOCKED), Err(DecryptError::PasswordRequired));
    }

    /// A stream filtered by `/Crypt` with the given `/DecodeParms`.
    fn crypt_stream(params: Object) -> Stream {
        let mut dict = Dictionary::new();
        dict.set(
            "Filter",
            Object::Array(vec![Object::Name(b"Crypt".to_vec())]),
        );
        dict.set("DecodeParms", params);
        Stream::new(dict, b"ciphertext".to_vec())
    }

    fn named(filter: &str) -> Object {
        let mut dict = Dictionary::new();
        dict.set("Name", Object::Name(filter.as_bytes().to_vec()));
        Object::Dictionary(dict)
    }

    /// `[<< /Name 9 0 R >>]`: the filter's name is an indirect object.
    fn indirect_name() -> Object {
        let mut dict = Dictionary::new();
        dict.set("Name", Object::Reference((9, 0)));
        Object::Array(vec![Object::Dictionary(dict)])
    }

    fn in_array(params: Object) -> Object {
        Object::Array(vec![params])
    }

    /// A V4 state with these `/CF` filters and this `/StmF` default.
    fn v4(filters: Vec<(&str, Arc<dyn CryptFilter>)>, stream_filter: &str) -> EncryptionState {
        v4_metadata(filters, stream_filter, true)
    }

    fn v4_metadata(
        filters: Vec<(&str, Arc<dyn CryptFilter>)>,
        stream_filter: &str,
        encrypt_metadata: bool,
    ) -> EncryptionState {
        let doc = Document::load_mem(AES_128).unwrap();
        EncryptionState::try_from(EncryptionVersion::V4 {
            document: &doc,
            encrypt_metadata,
            crypt_filters: filters
                .into_iter()
                .map(|(name, filter)| (name.as_bytes().to_vec(), filter))
                .collect(),
            stream_filter: stream_filter.as_bytes().to_vec(),
            string_filter: b"StdCF".to_vec(),
            owner_password: "owner",
            user_password: "",
            permissions: Permissions::default(),
        })
        .unwrap()
    }

    fn rc4() -> Arc<dyn CryptFilter> {
        Arc::new(Rc4CryptFilter)
    }

    fn clear() -> Arc<dyn CryptFilter> {
        Arc::new(IdentityCryptFilter)
    }

    #[test]
    fn flags_a_stream_lopdf_would_decrypt_with_another_filter() {
        let std_cf = v4(vec![("StdCF", rc4())], "StdCF");
        // Its own filter is Identity, but lopdf applies the RC4 default.
        let mut bare = crypt_stream(Object::Null);
        bare.dict.remove(b"DecodeParms");
        for stream in [
            crypt_stream(in_array(named("Identity"))),
            crypt_stream(in_array(Object::Null)),
            bare,
        ] {
            assert!(flagged(&stream, &std_cf));
        }
        // A name missing from /CF, and references, are not resolved.
        for params in [
            in_array(named("Other")),
            Object::Reference((9, 0)),
            indirect_name(),
        ] {
            assert!(flagged(&crypt_stream(params), &std_cf));
        }
        // Named in an array, but lopdf applies the Identity default.
        let identity_default = v4(vec![("StdCF", rc4())], "Identity");
        for params in [in_array(named("StdCF")), indirect_name()] {
            assert!(flagged(&crypt_stream(params), &identity_default));
        }
    }

    #[test]
    fn passes_a_stream_lopdf_decrypts_as_its_own_filter_would() {
        let std_cf = v4(vec![("StdCF", rc4()), ("AlsoRc4", rc4())], "StdCF");
        // The form lopdf reads.
        assert!(!flagged(&crypt_stream(named("Identity")), &std_cf));
        // Another form, naming the default, or a filter that runs the same way.
        for params in [in_array(named("StdCF")), in_array(named("AlsoRc4"))] {
            assert!(!flagged(&crypt_stream(params), &std_cf));
        }
        let identity_default = v4(vec![("StdCF", rc4())], "Identity");
        assert!(!flagged(
            &crypt_stream(in_array(Object::Null)),
            &identity_default
        ));
        // A default with no /CFM changes nothing, as Identity doesn't.
        let clear_default = v4(vec![("StdCF", rc4()), ("ClearCF", clear())], "ClearCF");
        assert!(!flagged(
            &crypt_stream(in_array(named("Identity"))),
            &clear_default
        ));
    }

    #[test]
    fn resolves_an_explicit_empty_name_through_cf() {
        // `/Name /` is a name like any other; only an empty default means Identity.
        let empty_rc4 = v4(vec![("", rc4())], "Identity");
        assert!(flagged(&crypt_stream(in_array(named(""))), &empty_rc4));
        let undeclared = v4(vec![("StdCF", rc4())], "Identity");
        assert!(flagged(&crypt_stream(in_array(named(""))), &undeclared));
        let empty_default = v4(vec![("StdCF", rc4())], "");
        assert!(!flagged(
            &crypt_stream(in_array(Object::Null)),
            &empty_default
        ));
    }

    #[test]
    fn flags_metadata_lopdf_leaves_encrypted() {
        // Under /EncryptMetadata false lopdf skips metadata, so it applies Identity.
        let clear_metadata = v4_metadata(vec![("StdCF", rc4())], "StdCF", false);
        let metadata = |params| {
            let mut stream = crypt_stream(params);
            stream.dict.set("Type", Object::Name(b"Metadata".to_vec()));
            stream
        };
        assert!(flagged(
            &metadata(in_array(named("StdCF"))),
            &clear_metadata
        ));
        // A null entry is an absent one: no parameters, or no name, means Identity.
        let mut null_name = Dictionary::new();
        null_name.set("Name", Object::Null);
        for params in [
            in_array(Object::Null),
            Object::Null,
            Object::Dictionary(null_name.clone()),
            in_array(Object::Dictionary(null_name)),
        ] {
            assert!(!flagged(&metadata(params), &clear_metadata));
        }
    }

    #[test]
    fn flags_an_indirect_name_in_the_form_lopdf_reads() {
        // lopdf reads a referenced /Name as Identity, so a StdCF stream stays encrypted.
        let std_cf = v4(vec![("StdCF", rc4())], "StdCF");
        let mut dict = Dictionary::new();
        dict.set("Name", Object::Reference((9, 0)));
        assert!(flagged(&crypt_stream(Object::Dictionary(dict)), &std_cf));
    }

    #[test]
    fn reports_an_object_stream_lopdf_cannot_unpack() {
        // lopdf can't decode a /Crypt filter, so the objects inside would be lost.
        let mut doc = Document::load_mem(PLAIN).unwrap();
        let mut dict = Dictionary::new();
        dict.set("Type", Object::Name(b"ObjStm".to_vec()));
        dict.set(
            "Filter",
            Object::Array(vec![
                Object::Name(b"Crypt".to_vec()),
                Object::Name(b"FlateDecode".to_vec()),
            ]),
        );
        dict.set("DecodeParms", named("Identity"));
        let (container, _) = doc.add_object(Stream::new(dict, b"x".to_vec()));
        // Superseded by an incremental save: no current entry points into it.
        assert!(!has_object_stream_lopdf_cannot_unpack(&doc));
        // Unless lopdf rebuilt the table, which can miss compressed entries.
        doc.xref_recovery = Some(XrefRecovery::Reconstructed);
        assert!(has_object_stream_lopdf_cannot_unpack(&doc));
        doc.xref_recovery = None;
        doc.reference_table.entries.insert(
            99,
            XrefEntry::Compressed {
                container,
                index: 0,
            },
        );
        assert!(has_object_stream_lopdf_cannot_unpack(&doc));
        // Object streams lopdf unpacked, as AES-256 has, are fine.
        let objstm = Document::load_mem(AES_256).unwrap();
        // Its containers stay loaded, and the xref still points into them.
        let used = objstm
            .reference_table
            .entries
            .values()
            .find_map(|e| match e {
                XrefEntry::Compressed { container, .. } => Some(*container),
                _ => None,
            });
        let container = used.expect("AES-256 fixture should use an object stream");
        assert!(
            objstm
                .get_object((container, 0))
                .unwrap()
                .as_stream()
                .unwrap()
                .dict
                .has_type(b"ObjStm")
        );
        assert!(!has_object_stream_lopdf_cannot_unpack(&objstm));
    }

    #[test]
    fn flags_a_crypt_filter_below_v4() {
        // RC4-128 is V2: no crypt filters, so RC4 is applied whatever a stream names.
        let mut doc = Document::load_mem(RC4_128).unwrap();
        assert!(!has_flagged_stream(&doc));
        doc.add_object(crypt_stream(in_array(named("Identity"))));
        assert!(has_flagged_stream(&doc));
    }

    #[test]
    fn ignores_object_streams_which_are_never_written() {
        // lopdf drops every object stream on save; one in use with /Crypt is
        // reported by has_object_stream_lopdf_cannot_unpack instead.
        let mut doc = Document::load_mem(AES_128).unwrap();
        let mut objstm = crypt_stream(in_array(named("Identity")));
        objstm.dict.set("Type", Object::Name(b"ObjStm".to_vec()));
        doc.add_object(objstm);
        assert!(!has_flagged_stream(&doc));
    }

    #[test]
    fn ignores_streams_lopdf_never_decrypts() {
        // AES-128: lopdf decrypted it while loading, with StdCF by default.
        let mut doc = Document::load_mem(AES_128).unwrap();
        assert!(!has_flagged_stream(&doc));
        let mut xref = crypt_stream(Object::Null);
        xref.dict.remove(b"DecodeParms");
        xref.dict.set("Type", Object::Name(b"XRef".to_vec()));
        doc.add_object(xref);
        assert!(!has_flagged_stream(&doc));
    }

    #[test]
    fn drops_the_crypt_stage_lopdf_has_applied() {
        // AES-128 decrypts streams with StdCF; one stream names it in an array.
        let mut doc = Document::load_mem(AES_128).unwrap();
        let mut dict = Dictionary::new();
        dict.set(
            "Filter",
            Object::Array(vec![
                Object::Name(b"Crypt".to_vec()),
                Object::Name(b"FlateDecode".to_vec()),
            ]),
        );
        dict.set(
            "DecodeParms",
            Object::Array(vec![named("StdCF"), Object::Null]),
        );
        let id = doc.add_object(Stream::new(dict, b"x".to_vec()));
        let mut only = Dictionary::new();
        only.set("Filter", Object::Name(b"Crypt".to_vec()));
        only.set("DecodeParms", named("StdCF"));
        let only_id = doc.add_object(Stream::new(only, b"y".to_vec()));

        let out = Document::load_mem(&write_decrypted(doc).unwrap()).unwrap();
        let dict = &out.get_object(id).unwrap().as_stream().unwrap().dict;
        assert_eq!(
            dict.get(b"Filter").unwrap(),
            &Object::Array(vec![Object::Name(b"FlateDecode".to_vec())])
        );
        assert!(dict.get(b"DecodeParms").is_err());
        let only = &out.get_object(only_id).unwrap().as_stream().unwrap().dict;
        assert!(only.get(b"Filter").is_err());
        assert!(only.get(b"DecodeParms").is_err());
    }

    /// RC4 by default (V4), with page 1's content left clear and exempted by
    /// `/Identity` in a `/DecodeParms` array. qpdf reads page 1 intact.
    const RC4_IDENTITY_ARRAY: &[u8] =
        include_bytes!("../../../../src/test/fixtures/pdf/rc4-identity-array.pdf");

    #[test]
    fn reports_a_clear_stream_lopdf_would_decrypt_with_the_default_filter() {
        assert_eq!(
            decrypt(RC4_IDENTITY_ARRAY),
            Err(DecryptError::UnsupportedCryptFilter)
        );
    }

    /// RC4 by default (V4), with a second filter `/ClearCF` of `/CFM /None`
    /// that page 1's clear content names in a `/DecodeParms` dictionary.
    /// pdf.js reads page 1 intact.
    const RC4_NONE_FILTER: &[u8] =
        include_bytes!("../../../../src/test/fixtures/pdf/rc4-none-filter.pdf");

    #[test]
    fn leaves_clear_a_stream_that_names_a_none_filter() {
        let out = decrypt(RC4_NONE_FILTER).unwrap();
        assert!(!has_encrypt(&out));
        assert_eq!(page_one_content(&out), page_one_content(PLAIN));
    }

    #[test]
    fn treats_a_none_filter_as_identity_but_not_as_the_applied_default() {
        // lopdf leaves /None filters out of its table, so the state has no ClearCF.
        let none = BTreeSet::from([b"ClearCF".to_vec()]);
        let identity_default = v4(vec![("StdCF", rc4())], "Identity");
        let std_cf = v4(vec![("StdCF", rc4())], "StdCF");
        let stream = crypt_stream(in_array(named("ClearCF")));
        assert!(!decrypted_with_wrong_filter(
            &stream,
            &identity_default,
            &none
        ));
        // In an array lopdf applies the RC4 default to bytes meant to stay clear.
        assert!(decrypted_with_wrong_filter(&stream, &std_cf, &none));
    }

    /// RC4 V4 whose `/StmF` default is a `/CFM /None` filter, with both pages'
    /// content clear. pdf.js reads both pages.
    const RC4_NONE_DEFAULT: &[u8] =
        include_bytes!("../../../../src/test/fixtures/pdf/rc4-none-default.pdf");

    #[test]
    fn reports_a_default_filter_lopdf_runs_as_rc4() {
        assert_eq!(
            decrypt(RC4_NONE_DEFAULT),
            Err(DecryptError::UnsupportedCryptFilter)
        );
    }

    /// `rc4-none-default.pdf`, but both streams name `/ClearCF` themselves, so
    /// neither takes the default. pdf.js reads both pages.
    const RC4_NONE_DEFAULT_UNUSED: &[u8] =
        include_bytes!("../../../../src/test/fixtures/pdf/rc4-none-default-unused.pdf");

    #[test]
    fn passes_a_none_stream_default_no_stream_takes() {
        let out = decrypt(RC4_NONE_DEFAULT_UNUSED).unwrap();
        assert!(!has_encrypt(&out));
        assert_eq!(page_one_content(&out), page_one_content(PLAIN));
    }

    #[test]
    fn reports_a_default_a_bare_stream_takes() {
        let doc = Document::load_mem(RC4_NONE_DEFAULT_UNUSED).unwrap();
        assert!(!ran_a_default_filter_as_rc4(&doc));
        let bare = || Stream::new(Dictionary::new(), b"x".to_vec());
        // lopdf unpacks an object stream's objects from what RC4 gives.
        let mut object_stream = bare();
        object_stream
            .dict
            .set("Type", Object::Name(b"ObjStm".to_vec()));
        // lopdf reads no parameters from an array, so the default applies.
        let in_array = crypt_stream(in_array(named("ClearCF")));
        for stream in [bare(), object_stream, in_array] {
            let mut doc = doc.clone();
            doc.add_object(stream);
            assert!(ran_a_default_filter_as_rc4(&doc));
        }
        // lopdf leaves a cross-reference stream alone.
        let mut xref = bare();
        xref.dict.set("Type", Object::Name(b"XRef".to_vec()));
        let mut doc = doc.clone();
        doc.add_object(xref);
        assert!(!ran_a_default_filter_as_rc4(&doc));
    }

    /// Overwrites every `from` with `to`, of the same length, so offsets hold.
    fn overwrite(bytes: &mut [u8], from: &[u8], to: &[u8]) {
        assert_eq!(from.len(), to.len());
        let mut at = 0;
        while let Some(found) = find(&bytes[at..], from) {
            bytes[at + found..at + found + to.len()].copy_from_slice(to);
            at += found + to.len();
        }
    }

    /// `rc4-none-filter.pdf` with a `/StrF` default `/CF` does not declare.
    fn undeclared_string_default() -> Vec<u8> {
        let mut bytes = RC4_NONE_FILTER.to_vec();
        overwrite(&mut bytes, b"/StrF /StdCF", b"/StrF /OffCF");
        bytes
    }

    #[test]
    fn reports_a_string_default_lopdf_ran_over_a_string() {
        assert_eq!(
            decrypt(&undeclared_string_default()),
            Err(DecryptError::UnsupportedCryptFilter)
        );
    }

    #[test]
    fn passes_a_string_default_in_a_file_with_no_strings() {
        // The only strings are the document information's: blank that object.
        let mut bytes = undeclared_string_default();
        let start = end_of(&bytes, 0, b"\n2 0 obj\n");
        let end = start + find(&bytes[start..], b"\nendobj").unwrap();
        bytes[start..end].fill(b' ');
        bytes[start..start + 5].copy_from_slice(b"<< >>");
        let out = decrypt(&bytes).unwrap();
        assert_eq!(page_one_content(&out), page_one_content(PLAIN));
        // A cross-reference stream's strings are never decrypted.
        let mut doc = Document::load_mem(&bytes).unwrap();
        let mut xref = Stream::new(Dictionary::new(), b"x".to_vec());
        xref.dict.set("Type", Object::Name(b"XRef".to_vec()));
        xref.dict.set("ID", Object::string_literal("id"));
        doc.add_object(xref);
        assert!(!ran_a_default_filter_as_rc4(&doc));
    }

    /// `aes-256-objstm.pdf` with a `/StrF` default `/CF` does not declare. Every
    /// string it has (the document information's) lives in an object stream.
    fn undeclared_string_default_in_object_stream() -> Vec<u8> {
        let mut bytes = AES_256.to_vec();
        overwrite(&mut bytes, b"/StrF /StdCF", b"/StrF /OffCF");
        bytes
    }

    #[test]
    fn passes_a_string_default_when_every_string_is_in_an_object_stream() {
        // lopdf decrypts an object stream with `/StmF` and never runs the
        // string default over the objects inside it.
        let bytes = undeclared_string_default_in_object_stream();
        let out = decrypt(&bytes).unwrap();
        assert!(!has_encrypt(&out));
        assert_eq!(page_one_content(&out), page_one_content(PLAIN));
    }

    #[test]
    fn reports_a_string_default_over_a_string_outside_an_object_stream() {
        // The same file with a string in an object of its own: lopdf runs the
        // default over that one.
        let bytes = undeclared_string_default_in_object_stream();
        let mut doc = Document::load_mem(&bytes).unwrap();
        assert!(!ran_a_default_filter_as_rc4(&doc));
        doc.add_object(Object::string_literal("outside"));
        assert!(ran_a_default_filter_as_rc4(&doc));
        // So does one the table can't place, since lopdf rebuilt it.
        let mut doc = Document::load_mem(&bytes).unwrap();
        doc.xref_recovery = Some(XrefRecovery::Reconstructed);
        assert!(ran_a_default_filter_as_rc4(&doc));
    }

    /// `/EFF /Identity` leaves embedded files clear, and page 1 holds one of 16
    /// bytes. pdf.js reads it intact. lopdf ignores `/EFF`: RC4 scrambles it.
    const RC4_CLEAR_ATTACHMENT: &[u8] =
        include_bytes!("../../../../src/test/fixtures/pdf/rc4-clear-attachment.pdf");
    /// The same under AES-128, where lopdf reads 16 bytes as an IV and nothing
    /// else, and empties it.
    const AES_128_CLEAR_ATTACHMENT: &[u8] =
        include_bytes!("../../../../src/test/fixtures/pdf/aes-128-clear-attachment.pdf");

    #[test]
    fn reports_a_clear_attachment_lopdf_would_damage() {
        for (name, bytes) in [
            ("rc4", RC4_CLEAR_ATTACHMENT),
            ("aes-128", AES_128_CLEAR_ATTACHMENT),
        ] {
            assert_eq!(
                decrypt(bytes),
                Err(DecryptError::UnsupportedCryptFilter),
                "{name}"
            );
        }
    }

    /// Whether an embedded file is reported under this `/StmF` default and
    /// encryption dictionary.
    fn flagged_embedded_file(stream_filter: &str, dictionary: Option<&Dictionary>) -> bool {
        let mut doc = Document::load_mem(PLAIN).unwrap();
        doc.encryption_state = Some(v4(vec![("StdCF", rc4())], stream_filter));
        let mut stream = Stream::new(Dictionary::new(), b"x".to_vec());
        stream
            .dict
            .set("Type", Object::Name(b"EmbeddedFile".to_vec()));
        doc.add_object(stream);
        has_embedded_file_decrypted_with_wrong_filter(&doc, dictionary, &BTreeSet::new())
    }

    fn with_eff(filter: &str) -> Dictionary {
        let mut dict = Dictionary::new();
        dict.set("EFF", Object::Name(filter.as_bytes().to_vec()));
        dict
    }

    #[test]
    fn passes_an_embedded_file_lopdf_decrypts_as_eff_asks() {
        for (stream_filter, dictionary) in [
            ("StdCF", Dictionary::new()),
            ("StdCF", with_eff("StdCF")),
            ("Identity", with_eff("Identity")),
        ] {
            assert!(!flagged_embedded_file(stream_filter, Some(&dictionary)));
        }
    }

    #[test]
    fn reports_an_embedded_file_whose_type_is_a_reference() {
        let mut doc = Document::load_mem(PLAIN).unwrap();
        doc.encryption_state = Some(v4(vec![("StdCF", rc4())], "Identity"));
        let kind = doc.add_object(Object::Name(b"EmbeddedFile".to_vec()));
        let mut stream = Stream::new(Dictionary::new(), b"x".to_vec());
        stream.dict.set("Type", Object::Reference(kind));
        doc.add_object(stream);
        assert!(has_embedded_file_decrypted_with_wrong_filter(
            &doc,
            Some(&with_eff("StdCF")),
            &BTreeSet::new()
        ));
    }

    #[test]
    fn reports_an_embedded_file_lopdf_may_decrypt_otherwise() {
        // Encrypted by `/EFF` alone: lopdf would leave it as ciphertext.
        assert!(flagged_embedded_file("Identity", Some(&with_eff("StdCF"))));
        assert!(flagged_embedded_file("StdCF", Some(&with_eff("Other"))));
        // The dictionary could not be read, so `/EFF` is unknown.
        assert!(flagged_embedded_file("StdCF", None));
    }

    /// `aes-128.pdf` with the last byte of page 1's ciphertext cut off.
    const AES_128_BAD_LENGTH: &[u8] =
        include_bytes!("../../../../src/test/fixtures/pdf/aes-128-bad-length.pdf");

    #[test]
    fn reports_a_stream_lopdf_could_not_decrypt() {
        assert_eq!(
            decrypt(AES_128_BAD_LENGTH),
            Err(DecryptError::DecryptionFailed)
        );
    }

    /// `aes-128.pdf` with page 1's ciphertext cut to its 16-byte IV.
    const AES_128_IV_ONLY: &[u8] =
        include_bytes!("../../../../src/test/fixtures/pdf/aes-128-iv-only.pdf");

    #[test]
    fn reports_a_stream_cut_to_its_iv() {
        // lopdf decrypts an IV and nothing else to empty content, unwarned.
        let doc = Document::load_mem(AES_128_IV_ONLY).unwrap();
        assert!(page_one_content(AES_128_IV_ONLY).trim().is_empty());
        assert!(has_unproven_empty_stream(AES_128_IV_ONLY, &doc));
        assert_eq!(
            decrypt(AES_128_IV_ONLY),
            Err(DecryptError::DecryptionFailed)
        );
    }

    #[test]
    fn reads_every_stream_of_an_encrypted_file_as_ciphertext() {
        // Each fixture loads with its encryption switched off, object streams
        // included, which lopdf can't unpack there. The page's stream is read
        // whole: a whole number of blocks, an IV and some data.
        for (name, bytes) in [
            ("aes-128", AES_128),
            ("aes-256", AES_256),
            ("rc4-128", RC4_128),
        ] {
            let raw = load_as_ciphertext(bytes).unwrap_or_else(|| panic!("{name} did not load"));
            assert!(raw.encryption_state.is_none(), "{name}");
            let encrypted = Document::load_mem(bytes).unwrap();
            for (id, object) in &encrypted.objects {
                let Ok(stream) = object.as_stream() else {
                    continue;
                };
                if stream.dict.has_type(b"ObjStm") {
                    continue;
                }
                let raw = raw
                    .objects
                    .get(id)
                    .and_then(|object| object.as_stream().ok());
                assert!(
                    raw.is_some_and(|raw| raw.content.len() >= stream.content.len()),
                    "{name} {id:?}"
                );
            }
        }
    }

    #[test]
    fn leaves_a_file_with_no_encryption_unreadable_as_ciphertext() {
        // A copy that still names an encryption dictionary can't be measured.
        assert!(load_as_ciphertext(PLAIN).is_some());
        assert!(load_as_ciphertext(b"not a pdf").is_none());
    }

    #[test]
    fn passes_streams_that_have_data() {
        for bytes in [PLAIN, AES_128, AES_256, RC4_128] {
            let doc = Document::load_mem(bytes).unwrap();
            assert!(!has_unproven_empty_stream(bytes, &doc));
        }
    }

    /// Where `needle` first ends in `haystack`, from `from` on.
    fn end_of(haystack: &[u8], from: usize, needle: &[u8]) -> usize {
        from + find(&haystack[from..], needle).unwrap() + needle.len()
    }

    /// `aes-128-iv-only.pdf` with its update's object 6 (page 1's content)
    /// written as `object`: the text between `6 0 obj` and `endobj`. The update
    /// is rebuilt after the file's first revision, so its offsets stay right.
    fn with_page_one_written_as(object: &[u8]) -> Vec<u8> {
        with_page_one_and_stale_entry(object, None)
    }

    /// `with_page_one_written_as`, plus an object 10 that nothing refers to,
    /// whose entry in the update's cross-reference table says `stale(offset)`,
    /// `offset` being where object 6 starts in the file.
    fn with_page_one_and_stale_entry(object: &[u8], stale: Option<&dyn Fn(u64) -> u64>) -> Vec<u8> {
        let first_revision = end_of(AES_128_IV_ONLY, 0, b"%%EOF\n");
        let mut out = AES_128_IV_ONLY[..first_revision].to_vec();
        out.push(b'\n');
        let offset = out.len();
        out.extend_from_slice(b"6 0 obj\n");
        out.extend_from_slice(object);
        out.extend_from_slice(b"endobj\n");
        let xref = out.len();
        let mut table = format!("xref\n6 1\n{offset:010} 00000 n \n");
        let mut size = 10;
        if let Some(stale) = stale {
            table.push_str(&format!("10 1\n{:010} 00000 n \n", stale(offset as u64)));
            size = 11;
        }
        out.extend_from_slice(
            format!(
                "{table}trailer << /Info 2 0 R /Root 1 0 R \
                 /ID [<58f8f2455fbf4c022b21af517c82837f><58f8f2455fbf4c022b21af517c82837f>] \
                 /Encrypt 9 0 R /Size {size} /Prev 2072 >>\nstartxref\n{xref}\n%%EOF\n"
            )
            .as_bytes(),
        );
        out
    }

    /// Sixteen bytes standing in for an IV: lopdf reads that and no data.
    const IV: &[u8; 16] = b"0123456789abcdef";

    fn iv_only_object(dictionary_and_keyword: &str, line_ending: &str) -> Vec<u8> {
        [
            dictionary_and_keyword.as_bytes(),
            IV,
            line_ending.as_bytes(),
            b"endstream\n",
        ]
        .concat()
    }

    #[test]
    fn reports_an_iv_only_stream_whatever_the_dictionary_says() {
        // The first `stream` in the object is not the keyword in these: a
        // comment, a name, a string. And lopdf allows spaces after the keyword.
        for dictionary_and_keyword in [
            "<< /Length 16 % the stream\n/Filter /FlateDecode >>\nstream\n",
            "<< /Length 16 /Note /mystream /Filter /FlateDecode >>\nstream\n",
            "<< /Length 16 /Note (a\nstream\n) /Filter /FlateDecode >>\nstream\n",
            "<< /Length 16 /Filter /FlateDecode >>\nstream  \n",
            "<< /Length 16 /Filter /FlateDecode >>\r\nstream \t\r\n",
        ] {
            let bytes = with_page_one_written_as(&iv_only_object(dictionary_and_keyword, "\n"));
            let doc = Document::load_mem(&bytes).unwrap();
            assert!(
                page_one_content(&bytes).trim().is_empty(),
                "{dictionary_and_keyword:?} is not read as empty"
            );
            assert!(
                has_unproven_empty_stream(&bytes, &doc),
                "{dictionary_and_keyword:?} is not reported"
            );
            assert_eq!(decrypt(&bytes), Err(DecryptError::DecryptionFailed));
        }
    }

    #[test]
    fn reports_an_iv_only_stream_with_any_line_ending_or_none() {
        for line_ending in ["", "\n", "\r", "\r\n"] {
            let bytes = with_page_one_written_as(&iv_only_object(
                "<< /Length 16 /Filter /FlateDecode >>\nstream\n",
                line_ending,
            ));
            assert_eq!(
                decrypt(&bytes),
                Err(DecryptError::DecryptionFailed),
                "{line_ending:?}"
            );
        }
    }

    #[test]
    fn reports_an_iv_only_stream_with_no_length() {
        let bytes = with_page_one_written_as(&iv_only_object(
            "<< /Filter /FlateDecode >>\nstream\n",
            "\n",
        ));
        assert_eq!(decrypt(&bytes), Err(DecryptError::DecryptionFailed));
    }

    /// `aes-128-iv-only.pdf` with an update that adds `count` objects (numbers
    /// 10 and up), each a stream with no `/Length` and no `endstream`, then one
    /// more that does end. lopdf reads the unterminated ones as empty.
    fn with_unterminated_streams(count: usize) -> Vec<u8> {
        let first_revision = end_of(AES_128_IV_ONLY, 0, b"%%EOF\n");
        let mut out = AES_128_IV_ONLY[..first_revision].to_vec();
        out.push(b'\n');
        let mut offsets = Vec::new();
        for number in 10..10 + count {
            offsets.push(out.len());
            out.extend_from_slice(
                format!("{number} 0 obj\n<< /Filter /FlateDecode >>\nstream\nendobj\n").as_bytes(),
            );
        }
        offsets.push(out.len());
        out.extend_from_slice(
            format!(
                "{} 0 obj\n<< /Length 0 >>\nstream\nendstream\nendobj\n",
                10 + count
            )
            .as_bytes(),
        );
        let xref = out.len();
        let mut table = format!("xref\n10 {}\n", offsets.len());
        for offset in &offsets {
            table.push_str(&format!("{offset:010} 00000 n \n"));
        }
        out.extend_from_slice(
            format!(
                "{table}trailer << /Info 2 0 R /Root 1 0 R \
                 /ID [<58f8f2455fbf4c022b21af517c82837f><58f8f2455fbf4c022b21af517c82837f>] \
                 /Encrypt 9 0 R /Size {} /Prev 2072 >>\nstartxref\n{xref}\n%%EOF\n",
                11 + count
            )
            .as_bytes(),
        );
        out
    }

    #[test]
    fn reports_an_unterminated_stream_without_scanning_past_its_object() {
        let bytes = with_unterminated_streams(20_000);
        let doc = Document::load_mem(&bytes).unwrap();
        let empty = doc
            .objects
            .iter()
            .filter(|((number, _), object)| {
                *number >= 10
                    && object
                        .as_stream()
                        .is_ok_and(|stream| stream.content.is_empty())
            })
            .count();
        assert!(
            empty > 1_000,
            "lopdf read only {empty} of them as empty streams"
        );
        // The data of each is unknown: its object ends before any `endstream`.
        // The check must stay linear in the file, and not read another
        // object's `endstream` as its own.
        let started = std::time::Instant::now();
        assert!(has_unproven_empty_stream(&bytes, &doc));
        assert_eq!(decrypt(&bytes), Err(DecryptError::DecryptionFailed));
        assert!(
            started.elapsed() < std::time::Duration::from_secs(2),
            "{:?}",
            started.elapsed()
        );
    }

    #[test]
    fn passes_a_clear_empty_stream_whose_dictionary_has_a_comment() {
        // An empty `/Crypt /Identity` stream, which lopdf leaves as written.
        // The comment holds a `stream`, and the dictionary bytes after it come
        // to 16 with the keyword: not an IV, and no data at all.
        let object = b"<< /Filter /Crypt /DecodeParms << /Name /Identity >> /Length 0 % stream\n\
                       /P /Q >>\nstream\nendstream\n";
        let bytes = with_page_one_written_as(object);
        let doc = Document::load_mem(&bytes).unwrap();
        assert!(!has_unproven_empty_stream(&bytes, &doc));
        assert!(decrypt(&bytes).is_ok());
    }

    /// An empty clear stream, intact, which lopdf leaves as written.
    const EMPTY_CLEAR_STREAM: &[u8] = b"<< /Filter /Crypt /DecodeParms << /Name /Identity >> \
                                         /Length 0 >>\nstream\nendstream\n";

    #[test]
    fn passes_an_intact_empty_stream_with_a_stale_entry_pointing_into_it() {
        // Object 10's entry points at the middle of `endstream`. lopdf can't
        // read an object there and skips it, and the file reads fine.
        let bytes = with_page_one_and_stale_entry(
            EMPTY_CLEAR_STREAM,
            Some(&|offset| {
                offset
                    + (find(EMPTY_CLEAR_STREAM, b"endstream").unwrap() + 3) as u64
                    + b"6 0 obj\n".len() as u64
            }),
        );
        let doc = Document::load_mem(&bytes).unwrap();
        assert!(!has_unproven_empty_stream(&bytes, &doc));
        assert!(decrypt(&bytes).is_ok());
    }

    #[test]
    fn passes_an_intact_empty_stream_with_an_out_of_range_stale_entry() {
        // Offsets past the file, up to the largest a table can hold. Added to
        // the header's position on a 32-bit target, those wrap.
        for stale in [1_000_000u64, 4_000_000_000, u64::from(u32::MAX)] {
            let bytes = with_page_one_and_stale_entry(EMPTY_CLEAR_STREAM, Some(&|_| stale));
            let doc = Document::load_mem(&bytes).unwrap();
            assert!(!has_unproven_empty_stream(&bytes, &doc), "{stale}");
            assert!(decrypt(&bytes).is_ok(), "{stale}");
        }
    }

    #[test]
    fn still_reports_an_iv_only_stream_with_a_stale_entry_in_the_file() {
        let bytes = with_page_one_and_stale_entry(
            &iv_only_object("<< /Length 16 /Filter /FlateDecode >>\nstream\n", "\n"),
            Some(&|offset| offset + 3),
        );
        assert_eq!(decrypt(&bytes), Err(DecryptError::DecryptionFailed));
    }

    /// `aes-128-iv-only.pdf` with an update that writes each of `objects`, a
    /// number, the generation its cross-reference entry gives, and the whole
    /// object text from `N G obj` to `endobj`, in order.
    fn with_update(objects: &[(u32, u16, &[u8])]) -> Vec<u8> {
        let first_revision = end_of(AES_128_IV_ONLY, 0, b"%%EOF\n");
        let mut out = AES_128_IV_ONLY[..first_revision].to_vec();
        out.push(b'\n');
        let mut table = String::from("xref\n");
        let mut size = 10;
        for (number, generation, object) in objects {
            table.push_str(&format!(
                "{number} 1\n{:010} {generation:05} n \n",
                out.len()
            ));
            out.extend_from_slice(object);
            size = size.max(number + 1);
        }
        let xref = out.len();
        out.extend_from_slice(
            format!(
                "{table}trailer << /Info 2 0 R /Root 1 0 R \
                 /ID [<58f8f2455fbf4c022b21af517c82837f><58f8f2455fbf4c022b21af517c82837f>] \
                 /Encrypt 9 0 R /Size {size} /Prev 2072 >>\nstartxref\n{xref}\n%%EOF\n"
            )
            .as_bytes(),
        );
        out
    }

    #[test]
    fn reports_an_unterminated_stream_beside_an_entry_with_another_generation() {
        // Object 10's entry says generation 1 and its header 0. lopdf loads it
        // all the same. Page 1's stream has no `endstream` or `/Length`, so it
        // reads as empty, and it must not borrow the `endstream` of 10's.
        let page = [
            b"6 0 obj\n<< /Filter /FlateDecode >>\nstream\n".as_slice(),
            IV,
            b"endobj\n",
        ]
        .concat();
        let neighbour = [b"10 0 obj\n".as_slice(), EMPTY_CLEAR_STREAM, b"endobj\n"].concat();
        let bytes = with_update(&[(6, 0, &page), (10, 1, &neighbour)]);
        assert!(page_one_content(&bytes).trim().is_empty());
        assert_eq!(decrypt(&bytes).err(), Some(DecryptError::DecryptionFailed));
    }

    #[test]
    fn reports_an_iv_that_holds_the_bytes_of_endstream() {
        // The IV is ciphertext, so any bytes will do. lopdf replaces `/Length`
        // with the decrypted size, 0, so it can't be read back from the loaded
        // document, and the IV's `endstream` is not the end of the stream.
        let iv = b"abcendstream1234";
        assert_eq!(iv.len(), 16);
        let object = |iv: &[u8]| {
            [
                b"6 0 obj\n<< /Length 16 /Filter /FlateDecode >>\nstream\n".as_slice(),
                iv,
                b"\nendstream\nendobj\n",
            ]
            .concat()
        };
        let bytes = with_update(&[(6, 0, &object(iv))]);
        assert!(page_one_content(&bytes).trim().is_empty());
        assert_eq!(decrypt(&bytes).err(), Some(DecryptError::DecryptionFailed));
    }

    #[test]
    fn reports_an_iv_that_ends_in_a_carriage_return() {
        // The IV's last byte and the line ending after it make a CR LF.
        let object = [
            b"6 0 obj\n<< /Length 16 /Filter /FlateDecode >>\nstream\n".as_slice(),
            b"0123456789abcde\r",
            b"\nendstream\nendobj\n",
        ]
        .concat();
        let bytes = with_update(&[(6, 0, &object)]);
        assert!(page_one_content(&bytes).trim().is_empty());
        assert_eq!(decrypt(&bytes).err(), Some(DecryptError::DecryptionFailed));
    }

    /// `with_update` object 6 with `iv` as the whole of an IV-only stream.
    fn iv_only_page_with(iv: &[u8]) -> Vec<u8> {
        let object = [
            b"6 0 obj\n<< /Length 16 /Filter /FlateDecode >>\nstream\n".as_slice(),
            iv,
            b"\nendstream\nendobj\n",
        ]
        .concat();
        with_update(&[(6, 0, &object)])
    }

    #[test]
    fn reports_an_iv_only_stream_with_a_real_valued_zero_length() {
        // lopdf reads `0.0` as 0 bytes without looking for `endstream`, and
        // rewrites `/Length` to the integer 0: a zero it was never told.
        let bytes = with_page_one_written_as(&iv_only_object(
            "<< /Length 0.0 /Filter /FlateDecode >>\nstream\n",
            "\n",
        ));
        assert!(page_one_content(&bytes).trim().is_empty());
        assert_eq!(decrypt(&bytes), Err(DecryptError::DecryptionFailed));
    }

    #[test]
    fn reports_a_page_stream_lopdf_dropped_with_an_iv_that_holds_endobj() {
        // lopdf ends the object at the IV's `endobj` and keeps no stream, so
        // the page's `/Contents` points at nothing. No stream is left to measure.
        let bytes = iv_only_page_with(b"abcendobj1234567");
        assert_eq!(decrypt(&bytes), Err(DecryptError::DecryptionFailed));
    }

    #[test]
    fn reports_a_page_whose_contents_array_names_a_missing_stream() {
        let mut doc = Document::with_version("1.5");
        let stream = doc.add_object(Stream::new(Dictionary::new(), b"q Q".to_vec()));
        let pages = doc.new_object_id();
        let page = doc.add_object(lopdf::dictionary! {
            "Type" => "Page",
            "Parent" => pages,
            "Contents" => vec![Object::Reference(stream), Object::Reference((99, 0))]
        });
        doc.objects.insert(
            pages,
            lopdf::dictionary! {
                "Type" => "Pages",
                "Kids" => vec![Object::Reference(page)],
                "Count" => 1
            }
            .into(),
        );
        let catalog = doc.add_object(lopdf::dictionary! { "Type" => "Catalog", "Pages" => pages });
        doc.trailer.set("Root", catalog);
        assert!(has_page_content_missing(&doc));
        doc.objects.remove(&page);
        doc.objects.insert(
            page,
            lopdf::dictionary! {
                "Type" => "Page",
                "Parent" => pages,
                "Contents" => vec![Object::Reference(stream)]
            }
            .into(),
        );
        assert!(!has_page_content_missing(&doc));
    }

    /// A document of `pages` pages that all have `/Contents` as `contents`
    /// builds it from references to `count` streams.
    fn document_with_contents(
        pages: usize,
        count: usize,
        contents: impl Fn(&mut Document, Vec<Object>) -> Object,
    ) -> Document {
        let mut doc = Document::with_version("1.5");
        let streams: Vec<Object> = (0..count)
            .map(|_| {
                Object::Reference(doc.add_object(Stream::new(Dictionary::new(), b"q Q".to_vec())))
            })
            .collect();
        let contents = contents(&mut doc, streams);
        let pages_id = doc.new_object_id();
        let kids: Vec<Object> = (0..pages)
            .map(|_| {
                Object::Reference(doc.add_object(lopdf::dictionary! {
                    "Type" => "Page",
                    "Parent" => pages_id,
                    "Contents" => contents.clone()
                }))
            })
            .collect();
        doc.objects.insert(
            pages_id,
            lopdf::dictionary! {
                "Type" => "Pages",
                "Kids" => kids,
                "Count" => pages as i64
            }
            .into(),
        );
        let catalog =
            doc.add_object(lopdf::dictionary! { "Type" => "Catalog", "Pages" => pages_id });
        doc.trailer.set("Root", catalog);
        doc
    }

    #[test]
    fn treats_content_that_is_an_existing_null_object_as_an_empty_page() {
        // A direct null is an empty page, and so is a reference to a null
        // object the file holds, whole or as an array entry. A reference to an
        // object the document doesn't hold may be a stream lopdf dropped.
        let indirect = document_with_contents(1, 1, |doc, _| {
            Object::Reference(doc.add_object(Object::Null))
        });
        assert!(!has_page_content_missing(&indirect));
        let in_array = document_with_contents(1, 1, |doc, mut streams| {
            streams.push(Object::Reference(doc.add_object(Object::Null)));
            streams.push(Object::Null);
            Object::Array(streams)
        });
        assert!(!has_page_content_missing(&in_array));
        let by_reference = document_with_contents(1, 1, |doc, mut streams| {
            streams.push(Object::Reference(doc.add_object(Object::Null)));
            Object::Reference(doc.add_object(Object::Array(streams)))
        });
        assert!(!has_page_content_missing(&by_reference));
        let missing = document_with_contents(1, 1, |_, _| Object::Reference((99_999, 0)));
        assert!(has_page_content_missing(&missing));
    }

    #[test]
    fn checks_a_content_array_the_pages_share_once() {
        // 400 pages naming one array of 2,000 streams: the array is checked
        // once, so the work follows the file's size, not pages times streams.
        let doc = document_with_contents(400, 2_000, |doc, streams| {
            Object::Reference(doc.add_object(Object::Array(streams)))
        });
        let mut inspected = 0;
        assert!(!page_content_missing(&doc, &mut inspected));
        assert!(inspected <= 2_000 + 400, "inspected {inspected} entries");
        // A bad entry in the shared array still fails the file.
        let bad = document_with_contents(400, 2_000, |doc, mut streams| {
            streams.push(Object::Reference((99_999, 0)));
            Object::Reference(doc.add_object(Object::Array(streams)))
        });
        assert!(has_page_content_missing(&bad));
    }

    #[test]
    fn passes_an_empty_stream_when_the_trailer_key_is_escaped() {
        // `/Encryp#74` is `/Encrypt` to lopdf: the copy must not decrypt.
        let mut bytes = with_page_one_written_as(EMPTY_CLEAR_STREAM);
        let at = bytes
            .windows(14)
            .rposition(|w| w == b"/Encrypt 9 0 R")
            .unwrap();
        bytes.splice(at..at + 8, b"/Encryp#74".iter().copied());
        assert!(
            Document::load_mem(&bytes)
                .unwrap()
                .encryption_state
                .is_some()
        );
        assert!(decrypt(&bytes).is_ok());
    }

    #[test]
    fn finds_every_spelling_of_the_encrypt_key() {
        let mut bytes =
            b"/Encrypt /Encryp#74 /#45ncrypt /Encrypted /Encry /#45#6e#63#72#79#70#74>>".to_vec();
        hide_encrypt_names(&mut bytes);
        assert_eq!(
            bytes,
            b"/_ncrypt /_ncryp#74 /_45ncrypt /Encrypted /Encry /_45#6e#63#72#79#70#74>>".to_vec()
        );
    }

    /// `aes-128.pdf`'s page 1 object: its dictionary text (from `<<`) and the
    /// ciphertext qpdf wrote for the content.
    fn page_one_as_qpdf_wrote_it() -> (String, Vec<u8>) {
        let object = end_of(AES_128, 0, b"\n6 0 obj\n");
        let data = end_of(AES_128, object, b"stream\n");
        let mut end = data + find(&AES_128[data..], b"endstream").unwrap();
        // The line ending before `endstream` is not part of the data.
        end -= (end - data) % 16;
        let dictionary = String::from_utf8(AES_128[object..data - b"stream\n".len()].to_vec());
        (dictionary.unwrap(), AES_128[data..end].to_vec())
    }

    /// `aes-128-iv-only.pdf`'s object 6 holding page 1's real ciphertext, with
    /// `/Length` written as `length` (the dictionary's own text is the
    /// integer that is right).
    fn page_one_with_length(length: &str) -> Vec<u8> {
        let (dictionary, data) = page_one_as_qpdf_wrote_it();
        let start = dictionary.find("/Length ").unwrap() + "/Length ".len();
        let stop = start
            + dictionary[start..]
                .find(|c: char| !c.is_ascii_digit())
                .unwrap();
        let dictionary = format!("{}{length}{}", &dictionary[..start], &dictionary[stop..]);
        with_page_one_written_as(
            &[dictionary.as_bytes(), b"stream\n", &data, b"\nendstream\n"].concat(),
        )
    }

    #[test]
    fn decrypts_a_page_read_from_a_direct_integer_length() {
        let (_, data) = page_one_as_qpdf_wrote_it();
        let bytes = page_one_with_length(&data.len().to_string());
        let out = decrypt(&bytes).unwrap();
        assert_eq!(page_one_content(&out), page_one_content(PLAIN));
    }

    #[test]
    fn reports_a_page_with_data_that_lopdf_left_unread_behind_a_real_length() {
        // An integral real `/Length` that is right. lopdf reads the data in its
        // second pass, after it decrypted the stream (empty), and says nothing.
        // The copy reads the data in that second pass too, and finds all of it,
        // but that is not what the decrypting load saw.
        let (_, data) = page_one_as_qpdf_wrote_it();
        let bytes = page_one_with_length(&format!("{}.0", data.len()));
        assert!(data.len() > 32);
        assert!(page_one_content(&bytes).trim().is_empty());
        assert_eq!(decrypt(&bytes), Err(DecryptError::DecryptionFailed));
    }

    #[test]
    fn reports_a_cut_stream_whose_length_the_decrypting_load_resolved_to_a_stale_value() {
        // `/Length` is a reference to an integer that is in an encrypted object
        // stream in the file this stands for. The decrypting load unpacked it
        // and found 32, which is wrong for the 16 bytes there, recovered the
        // real 16 from `endstream`, and decrypted them to nothing. The copy
        // can't unpack the object stream, and reads the page in its second
        // pass. Nothing lets that length stand in for what was read.
        let bytes = with_page_one_written_as(&iv_only_object(
            "<< /Length 7 0 R /Filter /FlateDecode >>\nstream\n",
            "\n",
        ));
        let mut doc = Document::load_mem(&bytes).unwrap();
        assert!(page_one_content(&bytes).trim().is_empty());
        doc.objects.insert((7, 0), Object::Integer(32));
        assert!(has_unproven_empty_stream(&bytes, &doc));
    }

    /// What lopdf writes for an AES stream with no data, as object 6's
    /// ciphertext: the IV and a block of padding.
    fn empty_aes_data() -> Vec<u8> {
        let state = Document::load_mem(AES_128)
            .unwrap()
            .encryption_state
            .unwrap();
        let mut stream = Object::Stream(Stream::new(Dictionary::new(), Vec::new()));
        lopdf::encryption::encrypt_object(&state, (6, 0), &mut stream).unwrap();
        let data = stream.as_stream().unwrap().content.clone();
        assert_eq!(data.len(), 32);
        data
    }

    /// `with_update` object 6: the empty stream above, `length` the text of its
    /// `/Length`.
    fn empty_aes_page(length: &str) -> Vec<u8> {
        [
            format!("6 0 obj\n<< /Length {length} /Filter /FlateDecode >>\nstream\n").as_bytes(),
            &empty_aes_data(),
            b"\nendstream\nendobj\n",
        ]
        .concat()
    }

    #[test]
    fn passes_an_empty_aes_stream_with_a_direct_integer_length() {
        let bytes = with_update(&[(6, 0, &empty_aes_page("32"))]);
        assert!(page_one_content(&bytes).trim().is_empty());
        let doc = Document::load_mem(&bytes).unwrap();
        assert!(!has_unproven_empty_stream(&bytes, &doc));
        assert!(decrypt(&bytes).is_ok());
    }

    #[test]
    fn passes_an_empty_aes_stream_whose_length_is_an_integer_object_in_the_file_body() {
        // lopdf reads the stream in its first pass, resolving the reference.
        // The copy resolves the same object, so both read the same 32 bytes.
        let bytes = with_update(&[
            (6, 0, &empty_aes_page("10 0 R")),
            (10, 0, b"10 0 obj\n32\nendobj\n"),
        ]);
        assert!(page_one_content(&bytes).trim().is_empty());
        assert!(decrypt(&bytes).is_ok());
    }

    #[test]
    fn reports_an_empty_aes_stream_lopdf_reads_in_its_second_pass() {
        // Fail closed: a real `/Length`, or a reference that names nothing,
        // is read over a length that nothing checked, so a legitimate empty
        // stream can't be told from one the decrypting load never read.
        let real = with_update(&[(6, 0, &empty_aes_page("32.0"))]);
        let missing = with_update(&[(6, 0, &empty_aes_page("11 0 R"))]);
        for (name, bytes) in [("real", real), ("unresolved", missing)] {
            assert_eq!(
                decrypt(&bytes),
                Err(DecryptError::DecryptionFailed),
                "{name}"
            );
        }
    }

    #[test]
    fn reports_an_aes_stream_whose_data_hides_a_terminator_after_the_iv() {
        // The data is ciphertext, so any bytes can sit there, a whole
        // `endstream` and `endobj` too. lopdf's decrypting load cuts the object
        // at the first `endobj`, recovers the stream from the terminator it
        // finds there, and so keeps the IV and nothing else: empty, unwarned.
        // The ciphertext copy reads all 32 bytes the `/Length` says, a whole
        // number of blocks, so the lengths can't tell the two apart. These 16
        // bytes after the IV are not an empty stream's padding block.
        let object = [
            b"6 0 obj\n<< /Length 32 /Filter /FlateDecode >>\nstream\n".as_slice(),
            IV,
            b"\nendstreamendobj",
            b"\nendstream\nendobj\n",
        ]
        .concat();
        let bytes = with_update(&[(6, 0, &object)]);
        let doc = Document::load_mem(&bytes).unwrap();
        let page = doc.get_object((6, 0)).unwrap().as_stream().unwrap();
        assert!(page.content.is_empty());
        assert_eq!(decrypt(&bytes).err(), Some(DecryptError::DecryptionFailed));
    }

    #[test]
    fn passes_an_aes_stream_a_producer_wrote_with_no_data_at_all() {
        // PDFBox writes a new empty stream as `/Length 0`, with no IV and no
        // padding, even in an AES-encrypted file. lopdf reads it in its first
        // pass and the result is empty, which is what the file holds.
        for ending in ["\n", "\r\n"] {
            let object = format!(
                "6 0 obj\n<< /Length 0 /Filter /FlateDecode >>\nstream{ending}endstream\nendobj\n"
            );
            let bytes = with_update(&[(6, 0, object.as_bytes())]);
            assert!(page_one_content(&bytes).trim().is_empty());
            assert!(decrypt(&bytes).is_ok(), "{ending:?}");
        }
    }

    #[test]
    fn reports_an_aes_stream_that_is_not_whole_blocks() {
        // 20 bytes: not a ciphertext any encryptor writes.
        let object = [
            b"6 0 obj\n<< /Length 20 /Filter /FlateDecode >>\nstream\n".as_slice(),
            b"0123456789abcdef0123",
            b"\nendstream\nendobj\n",
        ]
        .concat();
        let bytes = with_update(&[(6, 0, &object)]);
        assert_eq!(decrypt(&bytes), Err(DecryptError::DecryptionFailed));
    }

    #[test]
    fn reports_a_page_stream_lopdf_kept_only_the_dictionary_of() {
        // An `endobj` in a comment before `stream` ends the object there, so
        // lopdf keeps a dictionary for object 6, which `/Contents` still names.
        let (dictionary, data) = page_one_as_qpdf_wrote_it();
        let bytes = with_page_one_written_as(
            &[
                dictionary.as_bytes(),
                b"\n% endobj\nstream\n",
                &data,
                b"\nendstream\n",
            ]
            .concat(),
        );
        let doc = Document::load_mem(&bytes).unwrap();
        assert!(doc.get_object((6, 0)).unwrap().as_dict().is_ok());
        assert_eq!(decrypt(&bytes), Err(DecryptError::DecryptionFailed));
    }

    #[test]
    fn reports_a_stream_whose_padding_does_not_check_out() {
        // The last byte of page 1's ciphertext, flipped: a whole number of
        // blocks still, but the padding it decrypts to is wrong.
        let mut bytes = AES_128.to_vec();
        let object = end_of(&bytes, 0, b"\n6 0 obj\n");
        let data = end_of(&bytes, object, b"stream\n");
        bytes[data + 143] ^= 0xFF;
        assert_eq!(decrypt(&bytes).err(), Some(DecryptError::DecryptionFailed));
    }

    #[test]
    fn reports_a_string_lopdf_could_not_decrypt() {
        // The document information's first string, one byte short. Spaces keep
        // every later offset, and a hex string ignores them.
        let mut bytes = AES_128.to_vec();
        let object = end_of(&bytes, 0, b"\n2 0 obj\n");
        let hex = end_of(&bytes, object, b" <");
        let close = end_of(&bytes, hex, b">") - 1;
        bytes[close - 2..close].copy_from_slice(b"  ");
        assert_eq!(decrypt(&bytes), Err(DecryptError::DecryptionFailed));
    }

    #[test]
    fn a_failed_file_does_not_taint_the_next() {
        assert!(decrypt(AES_128_BAD_LENGTH).is_err());
        assert!(decrypt(AES_128).is_ok());
    }

    #[test]
    fn reports_bytes_that_are_not_a_pdf() {
        assert_eq!(decrypt(b"not a pdf"), Err(DecryptError::Unreadable));
    }
}
