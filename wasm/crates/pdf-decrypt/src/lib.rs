mod failures;

use std::collections::BTreeSet;

use lopdf::encryption::EncryptionState;
use lopdf::xref::{XrefEntry, XrefRecovery};
use lopdf::{Dictionary, Document, Object, ObjectStream, Stream};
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
/// which lopdf decrypts to empty content without a warning.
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
    if has_stream_cut_to_its_iv(bytes, &doc) {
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

/// Whether a stream was written as just an AES initialization vector. lopdf
/// decrypts that to empty content and says nothing, so the page would merge
/// blank as a success. No encryptor writes it: an empty stream is the IV and a
/// block of padding, 32 bytes. Decryption leaves no trace of the length, so
/// this reads it from the file, for each stream that came out empty.
fn has_stream_cut_to_its_iv(bytes: &[u8], doc: &Document) -> bool {
    if doc.encryption_state.is_none() {
        return false;
    }
    // As in lopdf, offsets count from the header.
    let header = find(bytes, b"%PDF-").unwrap_or(0);
    doc.objects.iter().any(|((number, _), object)| {
        let Ok(stream) = object.as_stream() else {
            return false;
        };
        if !stream.content.is_empty() {
            return false;
        }
        let Some(XrefEntry::Normal { offset, .. }) = doc.reference_table.entries.get(number)
        else {
            return false;
        };
        let Some(raw) = bytes.get(header + *offset as usize..) else {
            return false;
        };
        // The bytes between `stream` and `endstream`: the data and the line
        // ending before the keyword, which is at most two bytes.
        let Some(data) = raw_stream_data(raw) else {
            return false;
        };
        (IV_LENGTH..=IV_LENGTH + 2).contains(&data)
    })
}

const IV_LENGTH: usize = 16;

/// How many bytes lie between an object's `stream` keyword and its
/// `endstream`, counting the line ending that precedes the latter.
fn raw_stream_data(object: &[u8]) -> Option<usize> {
    let end = find(object, b"endobj").unwrap_or(object.len());
    let object = &object[..end];
    let keyword = find(object, b"stream")?;
    let after = &object[keyword + b"stream".len()..];
    let start = match after {
        [b'\r', b'\n', ..] => 2,
        [b'\n', ..] | [b'\r', ..] => 1,
        _ => return None,
    };
    Some(find(&after[start..], b"endstream")?)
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
        assert!(has_stream_cut_to_its_iv(AES_128_IV_ONLY, &doc));
        assert_eq!(
            decrypt(AES_128_IV_ONLY),
            Err(DecryptError::DecryptionFailed)
        );
    }

    #[test]
    fn passes_streams_that_have_data() {
        for bytes in [PLAIN, AES_128, AES_256, RC4_128] {
            let doc = Document::load_mem(bytes).unwrap();
            assert!(!has_stream_cut_to_its_iv(bytes, &doc));
        }
    }

    #[test]
    fn measures_a_streams_data_with_its_line_ending() {
        let sixteen = b"1 0 obj\n<< /Length 16 >>\nstream\n0123456789abcdef\nendstream\nendobj";
        assert_eq!(raw_stream_data(sixteen), Some(17));
        let crlf = b"1 0 obj << >> stream\r\n0123456789abcdef\r\nendstream endobj";
        assert_eq!(raw_stream_data(crlf), Some(18));
        // An empty stream written as an IV and a padding block is two blocks.
        let empty_stream = format!("1 0 obj << >> stream\n{}\nendstream endobj", "x".repeat(32));
        assert_eq!(raw_stream_data(empty_stream.as_bytes()), Some(33));
        assert_eq!(raw_stream_data(b"1 0 obj << >> endobj"), None);
    }

    /// Where `needle` first ends in `haystack`, from `from` on.
    fn end_of(haystack: &[u8], from: usize, needle: &[u8]) -> usize {
        from + find(&haystack[from..], needle).unwrap() + needle.len()
    }

    #[test]
    fn reports_a_stream_whose_padding_does_not_check_out() {
        // The last byte of page 1's ciphertext, flipped: a whole number of
        // blocks still, but the padding it decrypts to is wrong.
        let mut bytes = AES_128.to_vec();
        let object = end_of(&bytes, 0, b"\n6 0 obj\n");
        let data = end_of(&bytes, object, b"stream\n");
        bytes[data + 143] ^= 0xFF;
        assert_eq!(decrypt(&bytes), Err(DecryptError::DecryptionFailed));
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
