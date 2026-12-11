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
/// filter, unless `/EFF` leaves embedded files clear: those are taken from the
/// file as it is. And one with a stream or string lopdf could not decrypt,
/// which it keeps as it was. And one cut to an AES initialization vector with
/// no data, which lopdf decrypts to empty content without a warning. And one
/// whose page points at content lopdf dropped, which a cut stream can cause too.
pub fn decrypt(bytes: &[u8]) -> Result<Vec<u8>, DecryptError> {
    let (loaded, report) = failures::watch(|| Document::load_mem(bytes));
    let mut doc = loaded.map_err(|_| DecryptError::Unreadable)?;
    if doc.is_encrypted() {
        return Err(DecryptError::PasswordRequired);
    }
    let dictionary = encryption_dictionary(bytes, &doc);
    let none_filters = none_filters(dictionary.as_ref());
    let embedded = embedded_files(&doc, dictionary.as_ref(), &none_filters);
    // A clear embedded file may be one lopdf could not decrypt: it is taken
    // from the file below, whatever lopdf made of it.
    let clear = match &embedded {
        EmbeddedFiles::Clear(ids) => ids.clone(),
        _ => BTreeSet::new(),
    };
    if doc.encryption_state.is_some() && !report.failed_only_in(&clear) {
        return Err(DecryptError::DecryptionFailed);
    }
    if ran_a_default_filter_as_rc4(&doc)
        || has_object_stream_lopdf_cannot_unpack(&doc)
        || has_stream_decrypted_with_wrong_filter(&doc, &none_filters)
        || embedded == EmbeddedFiles::Refused
    {
        return Err(DecryptError::UnsupportedCryptFilter);
    }
    take_back_clear_embedded_files(bytes, &mut doc, &clear)?;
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
/// string) changes no length, and the streams' bytes are taken from the copy
/// only after a check that they are the file's (see
/// [`take_back_clear_embedded_files`]).
///
/// This runs outside [`failures::watch`], which is for the load that decrypts.
/// `None` when the copy still loads as an encrypted file, or doesn't load.
fn load_as_ciphertext(bytes: &[u8]) -> Option<Document> {
    load_hiding_encrypt_with(bytes, HIDDEN)
}

/// [`load_as_ciphertext`], with `mark` written over each `/Encrypt` name.
fn load_hiding_encrypt_with(bytes: &[u8], mark: u8) -> Option<Document> {
    let mut copy = bytes.to_vec();
    hide_encrypt_names(&mut copy, mark);
    let doc = Document::load_mem(&copy).ok()?;
    (doc.encryption_state.is_none() && !doc.trailer.has(b"Encrypt")).then_some(doc)
}

/// What [`hide_encrypt_names`] writes over a name's first character.
const HIDDEN: u8 = b'_';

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

/// What lopdf did to the embedded files of a file.
#[derive(Debug, PartialEq, Eq)]
enum EmbeddedFiles {
    /// It decrypted each as `/EFF` asks, or there is none to decrypt.
    AsAsked,
    /// It may have decrypted one with another method than `/EFF` asks, and
    /// this can't put that right.
    Refused,
    /// `/EFF` leaves these clear, and lopdf ran the `/StmF` default over them.
    Clear(BTreeSet<ObjectId>),
}

/// How lopdf treated the embedded files. lopdf never reads `/EFF`: it runs the
/// `/StmF` default on an embedded file with no `/Crypt` filter of its own,
/// which scrambles or empties a clear one. pdf.js applies `/EFF` to a
/// `/Type /EmbeddedFile` stream, the specification to the streams a file
/// specification's `/EF` reaches. A stream only the second reaches has no
/// answer both agree on, and is refused. Only `/EFF /Identity` (or a `/None`
/// filter) is put right, by taking the clear bytes from the file: another
/// method would have to be applied here.
/// Refused too when the dictionary can't be read, so `/EFF` is unknown; when
/// `/EF` reaches something that is not a stream here (lopdf drops one whose
/// data holds `endobj`), so an attachment is lost; and when a stream's `/Filter`
/// is or holds a reference, which may name `/Crypt` and which lopdf doesn't
/// follow.
fn embedded_files(
    doc: &Document,
    dictionary: Option<&Dictionary>,
    none_filters: &BTreeSet<Vec<u8>>,
) -> EmbeddedFiles {
    let Some(state) = doc.encryption_state.as_ref() else {
        return EmbeddedFiles::AsAsked;
    };
    // Crypt filters came with V4.
    if state.version() < 4 {
        return EmbeddedFiles::AsAsked;
    }
    // `None` when the dictionary, or the method `/EFF` names, is not known.
    let own = match dictionary.map(|dictionary| dictionary.get(b"EFF")) {
        // Without it, embedded files take the `/StmF` default, as in lopdf.
        Some(Err(_) | Ok(Object::Null)) => return EmbeddedFiles::AsAsked,
        Some(Ok(Object::Name(name))) => method_of(state, none_filters, name),
        Some(Ok(_)) | None => None,
    };
    if own.is_some() && own == default_stream_method(state) {
        return EmbeddedFiles::AsAsked;
    }
    let takes_default = |stream: &Stream| {
        !stream
            .filters()
            .is_ok_and(|filters| filters.contains(&&b"Crypt"[..]))
    };
    let typed: BTreeSet<ObjectId> = doc
        .objects
        .iter()
        .filter_map(|(id, object)| Some((*id, object.as_stream().ok()?)))
        .filter(|(_, stream)| is_embedded_file(doc, &stream.dict) && takes_default(stream))
        .map(|(id, _)| id)
        .collect();
    // What `/EF` (and `/RF`) reach, that `/Type` does not name or lopdf lost.
    let uncertain = reached_as_embedded_files(doc)
        .iter()
        .any(|id| match doc.objects.get(id) {
            Some(Object::Null) => false,
            Some(Object::Stream(stream)) => {
                !is_embedded_file(doc, &stream.dict) && takes_default(stream)
            }
            _ => true,
        });
    if typed.is_empty() && !uncertain {
        return EmbeddedFiles::AsAsked;
    }
    let names_its_filters = |id: &ObjectId| {
        doc.objects
            .get(id)
            .and_then(|object| object.as_stream().ok())
            .is_some_and(|stream| match stream.dict.get(b"Filter") {
                Err(_) | Ok(Object::Null) => true,
                Ok(_) => stream.filters().is_ok(),
            })
    };
    if own == Some(IDENTITY) && !uncertain && typed.iter().all(names_its_filters) {
        EmbeddedFiles::Clear(typed)
    } else {
        EmbeddedFiles::Refused
    }
}

/// The keys of a file specification's `/EF` and `/RF` dictionaries. Any other
/// key says the dictionary is something else that is named `EF` (a page's
/// marked-content resource, say).
const FILE_KEYS: [&[u8]; 5] = [b"F", b"UF", b"DOS", b"Mac", b"Unix"];

/// The objects the `/EF` entries (the embedded file streams of a file
/// specification) and the `/RF` entries (its related files) of any dictionary
/// refer to.
fn reached_as_embedded_files(doc: &Document) -> BTreeSet<ObjectId> {
    let mut reached = BTreeSet::new();
    // File specifications can share one of these. Each is read once.
    let mut read = HashSet::new();
    let mut pending: Vec<&Object> = doc.objects.values().collect();
    while let Some(object) = pending.pop() {
        let dict = match object {
            Object::Dictionary(dict) => dict,
            Object::Stream(stream) => &stream.dict,
            Object::Array(items) => {
                pending.extend(items);
                continue;
            }
            _ => continue,
        };
        for (key, value) in dict.iter() {
            pending.push(value);
            let related = match key.as_slice() {
                b"EF" => false,
                b"RF" => true,
                _ => continue,
            };
            let Ok((id, Object::Dictionary(entries))) = doc.dereference(value) else {
                continue;
            };
            if id.is_some_and(|id| !read.insert((id, related))) {
                continue;
            }
            for entry in FILE_KEYS.iter().filter_map(|key| entries.get(key).ok()) {
                if !related {
                    reached.extend(entry.as_reference().ok());
                    continue;
                }
                let Ok((id, Object::Array(items))) = doc.dereference(entry) else {
                    continue;
                };
                if id.is_none_or(|id| read.insert((id, related))) {
                    // The array holds the files' names too.
                    let is_name = |item: &Object| {
                        matches!(doc.dereference(item), Ok((_, Object::String(..))))
                    };
                    reached.extend(
                        items
                            .iter()
                            .filter(|item| !is_name(item))
                            .filter_map(|item| item.as_reference().ok()),
                    );
                }
            }
        }
    }
    reached
}

/// Puts back the bytes of the embedded files `/EFF` leaves clear. lopdf ran the
/// `/StmF` default over them, scrambling, emptying or (for AES) failing to
/// decrypt them, and says nothing sure about which. The file itself holds the
/// right bytes: the copy of it that [`load_as_ciphertext`] reads, whose streams
/// are as they are in the file. Nothing is put back unless all of this holds,
/// for each stream, and the file is refused otherwise:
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
fn take_back_clear_embedded_files(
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
        streams_as_in_the_file(bytes, b'~', ids),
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

    /// The content of each `/Type /EmbeddedFile` stream of an unencrypted file.
    fn attachments(pdf: &[u8]) -> Vec<Vec<u8>> {
        let doc = Document::load_mem(pdf).unwrap();
        assert!(doc.encryption_state.is_none() && !has_encrypt(pdf));
        doc.objects
            .values()
            .filter_map(|object| object.as_stream().ok())
            .filter(|stream| stream.dict.has_type(b"EmbeddedFile"))
            .map(|stream| {
                assert!(stream.filters().is_err(), "the attachment has no filter");
                stream.content.clone()
            })
            .collect()
    }

    #[test]
    fn decrypts_a_clear_attachment_whole() {
        let expected = page_one_content(PLAIN);
        for (name, bytes) in [
            ("rc4", RC4_CLEAR_ATTACHMENT),
            ("aes-128", AES_128_CLEAR_ATTACHMENT),
        ] {
            let out = decrypt(bytes).unwrap_or_else(|e| panic!("{name}: {e:?}"));
            assert_eq!(
                attachments(&out),
                vec![b"clear attachment".to_vec()],
                "{name}"
            );
            assert_eq!(page_one_content(&out), expected, "{name}");
        }
    }

    #[derive(Clone, Copy, Debug)]
    enum Method {
        Rc4,
        Aes128,
        Aes256,
    }

    /// The `/CF` filter named `StdCF`, and the state: `/StmF` and `/StrF` use it.
    fn state_for(method: Method, extra: Vec<(&str, Arc<dyn CryptFilter>)>) -> EncryptionState {
        use lopdf::encryption::crypt_filters::{Aes128CryptFilter, Aes256CryptFilter};
        let mut filters: Vec<(&str, Arc<dyn CryptFilter>)> = vec![(
            "StdCF",
            match method {
                Method::Rc4 => rc4(),
                Method::Aes128 => Arc::new(Aes128CryptFilter),
                Method::Aes256 => Arc::new(Aes256CryptFilter),
            },
        )];
        filters.extend(extra);
        if let Method::Aes256 = method {
            return EncryptionState::try_from(EncryptionVersion::V5 {
                encrypt_metadata: true,
                crypt_filters: filters
                    .into_iter()
                    .map(|(name, filter)| (name.as_bytes().to_vec(), filter))
                    .collect(),
                file_encryption_key: &[0x42; 32],
                stream_filter: b"StdCF".to_vec(),
                string_filter: b"StdCF".to_vec(),
                owner_password: "owner",
                user_password: "",
                permissions: Permissions::default(),
            })
            .unwrap();
        }
        v4(filters, "StdCF")
    }

    const MOD_DATE: &str = "D:20240101000000Z";

    /// The `/ModDate` of the attachment's `/Params`, in an unencrypted file.
    fn mod_date(pdf: &[u8]) -> Vec<u8> {
        let doc = Document::load_mem(pdf).unwrap();
        let params = doc
            .objects
            .values()
            .filter_map(|object| object.as_stream().ok())
            .find(|stream| stream.dict.has_type(b"EmbeddedFile"))
            .unwrap()
            .dict
            .get(b"Params")
            .and_then(Object::as_dict)
            .unwrap();
        params.get(b"ModDate").unwrap().as_str().unwrap().to_vec()
    }

    /// What a test changes in a file it builds.
    struct Build {
        method: Method,
        /// Further `/CF` filters.
        extra: Vec<(&'static str, Arc<dyn CryptFilter>)>,
        /// The `/EFF` entry, if any.
        eff: Option<&'static str>,
        /// Whether the attachment says `/Type /EmbeddedFile`.
        typed: bool,
    }

    impl Build {
        fn clear(method: Method) -> Build {
            Build {
                method,
                extra: Vec::new(),
                eff: Some("Identity"),
                typed: true,
            }
        }
    }

    /// `plain.pdf`, encrypted, with a file attachment annotation on page 1 for a
    /// stream written after the rest was encrypted, so it stays clear. `data`
    /// makes its bytes from the state and its object id. `tweak` changes the
    /// encrypted document before it is written.
    fn with_clear_attachment(
        build: &Build,
        data: impl FnOnce(&EncryptionState, ObjectId) -> Vec<u8>,
        tweak: impl FnOnce(&mut Document, ObjectId),
    ) -> Vec<u8> {
        let mut doc = Document::load_mem(PLAIN).unwrap();
        let id = Document::load_mem(AES_128)
            .unwrap()
            .trailer
            .get(b"ID")
            .unwrap()
            .clone();
        doc.trailer.set("ID", id);
        let state = state_for(build.method, build.extra.clone());
        let attachment = doc.new_object_id();
        let annotation = doc.add_object(lopdf::dictionary! {
            "Type" => "Annot",
            "Subtype" => "FileAttachment",
            "Rect" => vec![10.into(), 10.into(), 30.into(), 30.into()],
            "FS" => lopdf::dictionary! {
                "Type" => "Filespec",
                "EF" => lopdf::dictionary! { "F" => attachment }
            }
        });
        let page = *doc.get_pages().get(&1).unwrap();
        doc.get_object_mut(page)
            .unwrap()
            .as_dict_mut()
            .unwrap()
            .set("Annots", vec![Object::Reference(annotation)]);
        // Its dictionary holds strings, which `/StrF` encrypts as it does the
        // others: only the data stays clear, as `/EFF` has it.
        let mut dict = Dictionary::new();
        if build.typed {
            dict.set("Type", Object::Name(b"EmbeddedFile".to_vec()));
        }
        dict.set(
            "Params",
            lopdf::dictionary! { "ModDate" => Object::string_literal(MOD_DATE) },
        );
        doc.objects.insert(
            attachment,
            Object::Stream(Stream::new(dict, b"placeholder".to_vec())),
        );
        doc.encrypt(&state).unwrap();
        if let Some(eff) = build.eff {
            let encrypt = doc.trailer.get(b"Encrypt").unwrap().as_reference().unwrap();
            doc.get_object_mut(encrypt)
                .unwrap()
                .as_dict_mut()
                .unwrap()
                .set("EFF", Object::Name(eff.as_bytes().to_vec()));
        }
        let clear = data(&state, attachment);
        doc.get_object_mut(attachment)
            .unwrap()
            .as_stream_mut()
            .unwrap()
            .set_content(clear);
        tweak(&mut doc, attachment);
        let mut out = Vec::new();
        doc.save_to(&mut out).unwrap();
        out
    }

    fn no_tweak(_: &mut Document, _: ObjectId) {}

    /// Bytes of every kind, `length` of them.
    fn attachment_bytes(length: usize) -> Vec<u8> {
        (0..length).map(|i| (i * 7 + 3) as u8).collect()
    }

    const ATTACHMENT_LENGTHS: [usize; 13] = [0, 1, 10, 15, 16, 17, 31, 32, 33, 47, 48, 64, 1000];

    #[test]
    fn decrypts_a_clear_attachment_of_any_length() {
        let expected = page_one_content(PLAIN);
        for method in [Method::Rc4, Method::Aes128, Method::Aes256] {
            for length in ATTACHMENT_LENGTHS {
                let bytes = with_clear_attachment(
                    &Build::clear(method),
                    |_, _| attachment_bytes(length),
                    no_tweak,
                );
                let out =
                    decrypt(&bytes).unwrap_or_else(|e| panic!("{method:?}, {length} bytes: {e:?}"));
                assert_eq!(
                    attachments(&out),
                    vec![attachment_bytes(length)],
                    "{method:?}, {length} bytes"
                );
                assert_eq!(page_one_content(&out), expected, "{method:?}");
                assert_eq!(mod_date(&out), MOD_DATE.as_bytes(), "{method:?}");
            }
        }
    }

    #[test]
    fn keeps_a_clear_attachment_lopdf_decrypts_without_a_warning() {
        // Clear bytes that are also a valid ciphertext of "secret": lopdf runs
        // the default over them, finds nothing wrong, and keeps the plain text.
        for method in [Method::Aes128, Method::Aes256] {
            let ciphertext = |state: &EncryptionState, id: ObjectId| {
                let mut object = Object::Stream(Stream::new(Dictionary::new(), b"secret".to_vec()));
                lopdf::encryption::encrypt_object(state, id, &mut object).unwrap();
                object.as_stream().unwrap().content.clone()
            };
            let bytes = with_clear_attachment(&Build::clear(method), ciphertext, no_tweak);
            let (loaded, report) = failures::watch(|| Document::load_mem(&bytes));
            assert!(
                report.decrypted_all(),
                "{method:?}: the trap needs no warning"
            );
            let loaded = loaded.unwrap();
            let seen = loaded
                .objects
                .values()
                .filter_map(|object| object.as_stream().ok())
                .find(|stream| stream.dict.has_type(b"EmbeddedFile"))
                .unwrap();
            assert_eq!(seen.content, b"secret", "{method:?}: lopdf decrypts it");
            let out = decrypt(&bytes).unwrap();
            let kept = attachments(&out);
            assert_eq!(kept.len(), 1);
            assert_ne!(kept[0], b"secret", "{method:?}");
            assert_eq!(kept[0].len() % 16, 0, "{method:?}: the ciphertext, whole");
        }
    }

    #[test]
    fn still_reports_a_page_lopdf_could_not_decrypt_beside_a_clear_attachment() {
        let cut_page = |doc: &mut Document, _: ObjectId| {
            let page = *doc.get_pages().get(&1).unwrap();
            let id = doc.get_page_contents(page)[0];
            let stream = doc.get_object_mut(id).unwrap().as_stream_mut().unwrap();
            let shorter = stream.content[..stream.content.len() - 1].to_vec();
            stream.set_content(shorter);
        };
        let bytes = with_clear_attachment(
            &Build::clear(Method::Aes128),
            |_, _| attachment_bytes(10),
            cut_page,
        );
        assert_eq!(decrypt(&bytes), Err(DecryptError::DecryptionFailed));
    }

    #[test]
    fn reports_a_clear_attachment_that_names_encrypt() {
        // The copy that reads the attachment hides each `/Encrypt`, inside the
        // data too, so the bytes it reads are not the file's.
        for method in [Method::Rc4, Method::Aes128, Method::Aes256] {
            let bytes = with_clear_attachment(
                &Build::clear(method),
                |_, _| b"%PDF-1.7 << /Encrypt 9 0 R >>".to_vec(),
                no_tweak,
            );
            assert_eq!(
                decrypt(&bytes),
                Err(DecryptError::DecryptionFailed),
                "{method:?}"
            );
        }
    }

    #[test]
    fn reports_an_attachment_whose_dictionary_is_not_the_one_the_copy_reads() {
        // The copy hides a key named `Encrypt` in the stream's dictionary too,
        // so it is not the object lopdf loaded.
        let name_encrypt = |doc: &mut Document, id: ObjectId| {
            let stream = doc.get_object_mut(id).unwrap().as_stream_mut().unwrap();
            stream.dict.set("Encrypt", Object::Null);
        };
        let bytes = with_clear_attachment(
            &Build::clear(Method::Rc4),
            |_, _| attachment_bytes(20),
            name_encrypt,
        );
        assert_eq!(decrypt(&bytes), Err(DecryptError::DecryptionFailed));
    }

    #[test]
    fn reports_an_attachment_an_eff_filter_other_than_identity_encrypts() {
        // `/EFF` names a real filter that is not the default: not applied here.
        let build = |eff| Build {
            method: Method::Aes128,
            extra: vec![("Rc4Only", rc4())],
            eff: Some(eff),
            typed: true,
        };
        for eff in ["Rc4Only", "Undeclared"] {
            let bytes = with_clear_attachment(&build(eff), |_, _| attachment_bytes(20), no_tweak);
            // A 20-byte one also fails AES, which is refused first.
            assert!(decrypt(&bytes).is_err(), "{eff}");
            let bytes = with_clear_attachment(&build(eff), |_, _| attachment_bytes(32), no_tweak);
            assert!(decrypt(&bytes).is_err(), "{eff}");
        }
    }

    /// Adds a second clear attachment holding `data` to the file specification
    /// that has the first.
    fn add_second_attachment(doc: &mut Document, data: &[u8]) -> ObjectId {
        let second = doc.add_object(Stream::new(
            lopdf::dictionary! { "Type" => "EmbeddedFile" },
            data.to_vec(),
        ));
        for object in doc.objects.values_mut() {
            let Ok(files) = object
                .as_dict_mut()
                .and_then(|dict| dict.get_mut(b"FS"))
                .and_then(Object::as_dict_mut)
                .and_then(|specification| specification.get_mut(b"EF"))
                .and_then(Object::as_dict_mut)
            else {
                continue;
            };
            files.set("UF", Object::Reference(second));
        }
        second
    }

    #[test]
    fn decrypts_two_clear_attachments() {
        let bytes = with_clear_attachment(
            &Build::clear(Method::Rc4),
            |_, _| attachment_bytes(20),
            |doc, _| {
                add_second_attachment(doc, b"the second one");
            },
        );
        let mut kept = attachments(&decrypt(&bytes).unwrap());
        kept.sort();
        let mut expected = vec![attachment_bytes(20), b"the second one".to_vec()];
        expected.sort();
        assert_eq!(kept, expected);
    }

    #[test]
    fn reports_a_clear_attachment_lopdf_dropped() {
        // lopdf ends an object it decrypts at the first `endobj`, so it drops
        // an attachment that holds one. The other attachment is whole, and the
        // output would link to a file it doesn't have.
        for method in [Method::Rc4, Method::Aes128, Method::Aes256] {
            let bytes = with_clear_attachment(
                &Build::clear(method),
                |_, _| attachment_bytes(20),
                |doc, _| {
                    add_second_attachment(doc, b"text\nendobj\nmore text");
                },
            );
            let (loaded, _) = failures::watch(|| Document::load_mem(&bytes).unwrap());
            let embedded = loaded
                .objects
                .values()
                .filter(|object| {
                    object
                        .as_stream()
                        .is_ok_and(|stream| stream.dict.has_type(b"EmbeddedFile"))
                })
                .count();
            assert_eq!(embedded, 1, "{method:?}: lopdf drops the second");
            assert!(decrypt(&bytes).is_err(), "{method:?}");
        }
    }

    #[test]
    fn reports_a_clear_attachment_whose_filter_is_a_reference() {
        // It may name `/Crypt`, with a filter of its own that is not `/EFF`:
        // lopdf doesn't look, so the bytes may not be clear.
        for in_array in [false, true] {
            let indirect = |doc: &mut Document, id: ObjectId| {
                let filter = Object::Reference(doc.add_object(Object::Name(b"Crypt".to_vec())));
                let stream = doc.get_object_mut(id).unwrap().as_stream_mut().unwrap();
                let filter = if in_array {
                    Object::Array(vec![filter])
                } else {
                    filter
                };
                stream.dict.set("Filter", filter);
                stream.dict.set("DecodeParms", named("StdCF"));
            };
            let bytes = with_clear_attachment(
                &Build::clear(Method::Rc4),
                |_, _| attachment_bytes(20),
                indirect,
            );
            assert_eq!(
                decrypt(&bytes),
                Err(DecryptError::UnsupportedCryptFilter),
                "in an array: {in_array}"
            );
        }
    }

    #[test]
    fn leaves_an_attachment_encrypted_as_the_default_alone() {
        // No `/EFF`, or one that runs the default's method: lopdf is right, and
        // the attachment is not taken from the file.
        for eff in [None, Some("StdCF")] {
            let build = Build {
                eff,
                ..Build::clear(Method::Aes128)
            };
            let secret = |state: &EncryptionState, id: ObjectId| {
                let mut object = Object::Stream(Stream::new(Dictionary::new(), b"secret".to_vec()));
                lopdf::encryption::encrypt_object(state, id, &mut object).unwrap();
                object.as_stream().unwrap().content.clone()
            };
            let out = decrypt(&with_clear_attachment(&build, secret, no_tweak)).unwrap();
            assert_eq!(attachments(&out), vec![b"secret".to_vec()], "{eff:?}");
        }
    }

    #[test]
    fn reports_a_stream_the_ef_entry_reaches_that_is_not_typed_embedded_file() {
        // pdf.js applies `/EFF` by `/Type`, the specification by `/EF`: the two
        // disagree, so which one the file means is not known.
        let build = Build {
            typed: false,
            ..Build::clear(Method::Rc4)
        };
        let bytes = with_clear_attachment(&build, |_, _| attachment_bytes(20), no_tweak);
        assert_eq!(decrypt(&bytes), Err(DecryptError::UnsupportedCryptFilter));
    }

    /// An AES-256 file written as qpdf and Acrobat write one: a cross-reference
    /// stream, and the catalog, the page and the annotation with its file
    /// specification in an encrypted object stream. Only the attachment (object
    /// 5) is clear, `/EFF /Identity`.
    fn object_stream_file(typed: bool, data: &[u8]) -> Vec<u8> {
        let state = state_for(Method::Aes256, Vec::new());
        // The encryption dictionary as lopdf writes it, with `/EFF`.
        let mut scratch = Document::with_version("1.7");
        scratch.encrypt(&state).unwrap();
        let encrypt = scratch
            .trailer
            .get(b"Encrypt")
            .unwrap()
            .as_reference()
            .unwrap();
        scratch
            .get_object_mut(encrypt)
            .unwrap()
            .as_dict_mut()
            .unwrap()
            .set("EFF", Object::Name(b"Identity".to_vec()));
        let mut saved = Vec::new();
        scratch.save_to(&mut saved).unwrap();
        let start = find(&saved, b" obj").unwrap() + 4;
        let encrypt = &saved[start..start + find(&saved[start..], b"endobj").unwrap()];

        let bodies = [
            (1, "<< /Type /Catalog /Pages 2 0 R >>"),
            (2, "<< /Type /Pages /Kids [3 0 R] /Count 1 >>"),
            (
                3,
                "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 100 100] /Annots [7 0 R] >>",
            ),
            (
                7,
                "<< /Type /Annot /Subtype /FileAttachment /Rect [10 10 30 30] \
                 /FS << /Type /Filespec /EF << /F 5 0 R >> >> >>",
            ),
        ];
        let (mut header, mut text) = (String::new(), String::new());
        for (number, body) in bodies {
            header.push_str(&format!("{number} {} ", text.len()));
            text.push_str(body);
            text.push('\n');
        }
        let first = header.len();
        let mut container = Dictionary::new();
        container.set("Type", Object::Name(b"ObjStm".to_vec()));
        container.set("N", bodies.len() as i64);
        container.set("First", first as i64);
        let mut container = Object::Stream(Stream::new(
            container,
            format!("{header}{text}").into_bytes(),
        ));
        lopdf::encryption::encrypt_object(&state, (4, 0), &mut container).unwrap();
        let container = container.as_stream().unwrap();

        let kind = if typed { "/Type /EmbeddedFile " } else { "" };
        let mut out = b"%PDF-1.7\n".to_vec();
        let mut at = Vec::new();
        for object in [
            (
                5,
                format!("<< {kind}/Length {} >>\nstream\n", data.len()).into_bytes(),
                data.to_vec(),
            ),
            (6, encrypt.to_vec(), Vec::new()),
            (
                4,
                format!(
                    "<< /Type /ObjStm /N {} /First {first} /Length {} >>\nstream\n",
                    bodies.len(),
                    container.content.len()
                )
                .into_bytes(),
                container.content.clone(),
            ),
        ] {
            at.push((object.0, out.len()));
            out.extend_from_slice(format!("{} 0 obj\n", object.0).as_bytes());
            out.extend_from_slice(&object.1);
            if !object.2.is_empty() || object.0 != 6 {
                out.extend_from_slice(&object.2);
                out.extend_from_slice(b"\nendstream");
            }
            out.extend_from_slice(b"\nendobj\n");
        }
        let offset = |number: usize| at.iter().find(|(n, _)| *n == number).unwrap().1 as u32;
        let xref = out.len();
        // Type, then the offset (or the container) and the generation (or index).
        let rows: [(u8, u32, u16); 9] = [
            (0, 0, 65535),
            (2, 4, 0),
            (2, 4, 1),
            (2, 4, 2),
            (1, offset(4), 0),
            (1, offset(5), 0),
            (1, offset(6), 0),
            (2, 4, 3),
            (1, xref as u32, 0),
        ];
        let table: Vec<u8> = rows
            .iter()
            .flat_map(|(kind, middle, last)| {
                [&[*kind][..], &middle.to_be_bytes(), &last.to_be_bytes()].concat()
            })
            .collect();
        out.extend_from_slice(
            format!(
                "8 0 obj\n<< /Type /XRef /Size 9 /W [1 4 2] /Root 1 0 R /Encrypt 6 0 R /Length {} >>\nstream\n",
                table.len()
            )
            .as_bytes(),
        );
        out.extend_from_slice(&table);
        out.extend_from_slice(
            format!("\nendstream\nendobj\nstartxref\n{xref}\n%%EOF\n").as_bytes(),
        );
        out
    }

    #[test]
    fn finds_the_streams_ef_and_rf_entries_reach() {
        let mut doc = Document::new();
        // Ids the document does not give out itself.
        let [a, b, c, d] = [(101, 0), (102, 0), (103, 0), (104, 0)];
        // `/EF` direct, `/EF` as a reference, and `/RF` with its array a reference.
        let ef_object = doc.add_object(lopdf::dictionary! { "F" => b });
        // A name in the array may be a reference too: it is no stream.
        let name = doc.add_object(Object::string_literal("name"));
        let list = doc.add_object(vec![
            Object::string_literal("name"),
            Object::Reference(c),
            Object::Reference(name),
            Object::Reference(c),
        ]);
        doc.add_object(lopdf::dictionary! {
            "EF" => lopdf::dictionary! { "F" => a },
            "Nested" => vec![Object::Dictionary(lopdf::dictionary! {
                "EF" => ef_object,
                "RF" => lopdf::dictionary! { "F" => list }
            })]
        });
        // A key that merely has a reference is not one.
        doc.add_object(lopdf::dictionary! { "Other" => lopdf::dictionary! { "F" => d } });
        // Nor is a resource that happens to be named `EF`.
        doc.add_object(lopdf::dictionary! { "EF" => lopdf::dictionary! { "OCGs" => d } });
        assert_eq!(reached_as_embedded_files(&doc), BTreeSet::from([a, b, c]));
    }

    #[test]
    fn decrypts_a_clear_attachment_in_an_object_stream_file() {
        for length in [0, 1, 15, 16, 17, 32, 33] {
            let bytes = object_stream_file(true, &attachment_bytes(length));
            let doc = Document::load_mem(&bytes).unwrap();
            assert!(doc.encryption_state.is_some() && doc.get_pages().len() == 1);
            let out = decrypt(&bytes).unwrap_or_else(|e| panic!("{length} bytes: {e:?}"));
            assert_eq!(
                attachments(&out),
                vec![attachment_bytes(length)],
                "{length}"
            );
        }
    }

    #[test]
    fn reports_an_untyped_attachment_whose_file_specification_is_in_an_object_stream() {
        let bytes = object_stream_file(false, &attachment_bytes(20));
        let doc = Document::load_mem(&bytes).unwrap();
        let dictionary = encryption_dictionary(&bytes, &doc);
        assert_eq!(
            embedded_files(&doc, dictionary.as_ref(), &BTreeSet::new()),
            EmbeddedFiles::Refused
        );
        assert!(decrypt(&bytes).is_err());
    }

    #[test]
    fn reports_a_clear_attachment_with_no_length() {
        // The parser reads such a stream in a second pass, over a length it
        // does not have. Whatever it keeps is a guess.
        for method in [Method::Rc4, Method::Aes128] {
            let mut bytes =
                with_clear_attachment(&Build::clear(method), |_, _| attachment_bytes(20), no_tweak);
            let at = find(&bytes, b"/Length 20>>stream").expect("the attachment");
            bytes[at + b"/Lengt".len()] = b'x';
            assert_eq!(
                decrypt(&bytes),
                Err(DecryptError::DecryptionFailed),
                "{method:?}"
            );
        }
    }

    #[test]
    fn reports_a_clear_attachment_with_a_real_length() {
        // An integral real is read in the second pass too, after lopdf
        // decrypted the stream (to nothing): the copy finds all the bytes
        // there, but not by the pass the decrypting load took.
        let real_length = |doc: &mut Document, id: ObjectId| {
            let stream = doc.get_object_mut(id).unwrap().as_stream_mut().unwrap();
            stream.dict.set("Length", Object::Real(20.0));
        };
        for method in [Method::Rc4, Method::Aes128] {
            let bytes = with_clear_attachment(
                &Build::clear(method),
                |_, _| attachment_bytes(20),
                real_length,
            );
            assert!(find(&bytes, b"/Length 20.0").is_some());
            assert_eq!(
                decrypt(&bytes),
                Err(DecryptError::DecryptionFailed),
                "{method:?}"
            );
        }
    }

    #[test]
    fn reports_a_clear_attachment_whose_length_is_wrong() {
        // The data is not the `/Length` bytes the file says, so what the stream
        // holds is a guess.
        for method in [Method::Rc4, Method::Aes128] {
            let mut bytes =
                with_clear_attachment(&Build::clear(method), |_, _| attachment_bytes(20), no_tweak);
            let at = find(&bytes, b"/Length 20>>stream").expect("the attachment");
            let length = at + b"/Length ".len();
            bytes.splice(length..length + 2, b"19".iter().copied());
            assert!(decrypt(&bytes).is_err(), "{method:?}");
        }
    }

    /// Whether an embedded file is reported under this `/StmF` default and
    /// encryption dictionary.
    fn embedded_under(stream_filter: &str, dictionary: Option<&Dictionary>) -> EmbeddedFiles {
        let mut doc = Document::load_mem(PLAIN).unwrap();
        doc.encryption_state = Some(v4(vec![("StdCF", rc4())], stream_filter));
        let mut stream = Stream::new(Dictionary::new(), b"x".to_vec());
        stream
            .dict
            .set("Type", Object::Name(b"EmbeddedFile".to_vec()));
        doc.add_object(stream);
        embedded_files(&doc, dictionary, &BTreeSet::new())
    }

    fn flagged_embedded_file(stream_filter: &str, dictionary: Option<&Dictionary>) -> bool {
        embedded_under(stream_filter, dictionary) == EmbeddedFiles::Refused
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
            assert_eq!(
                embedded_under(stream_filter, Some(&dictionary)),
                EmbeddedFiles::AsAsked
            );
        }
    }

    #[test]
    fn takes_an_embedded_file_clear_under_eff_identity() {
        for eff in ["Identity", "Clear"] {
            let mut dictionary = with_eff(eff);
            let mut none = Dictionary::new();
            none.set("CFM", Object::Name(b"None".to_vec()));
            let mut filters = Dictionary::new();
            filters.set("Clear", Object::Dictionary(none));
            dictionary.set("CF", Object::Dictionary(filters));
            let mut doc = Document::load_mem(PLAIN).unwrap();
            doc.encryption_state = Some(v4(vec![("StdCF", rc4())], "StdCF"));
            let mut stream = Stream::new(Dictionary::new(), b"x".to_vec());
            stream
                .dict
                .set("Type", Object::Name(b"EmbeddedFile".to_vec()));
            let id = doc.add_object(stream);
            let none_filters = none_filters(Some(&dictionary));
            assert_eq!(
                embedded_files(&doc, Some(&dictionary), &none_filters),
                EmbeddedFiles::Clear(BTreeSet::from([id])),
                "{eff}"
            );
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
        assert_eq!(
            embedded_files(&doc, Some(&with_eff("StdCF")), &BTreeSet::new()),
            EmbeddedFiles::Refused
        );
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
        hide_encrypt_names(&mut bytes, HIDDEN);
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
