//! Fixtures and builders the modules' tests share.

use std::sync::Arc;

use lopdf::encryption::EncryptionState;
use lopdf::encryption::crypt_filters::{CryptFilter, IdentityCryptFilter, Rc4CryptFilter};
use lopdf::{Dictionary, Document, EncryptionVersion, Object, Permissions, Stream};

use crate::dictionary::find;

pub(crate) const PLAIN: &[u8] = include_bytes!("../../../../src/test/fixtures/pdf/plain.pdf");

pub(crate) const RC4_128: &[u8] = include_bytes!("../../../../src/test/fixtures/pdf/rc4-128.pdf");

pub(crate) const AES_128: &[u8] = include_bytes!("../../../../src/test/fixtures/pdf/aes-128.pdf");

pub(crate) const AES_256: &[u8] =
    include_bytes!("../../../../src/test/fixtures/pdf/aes-256-objstm.pdf");

/// A stream filtered by `/Crypt` with the given `/DecodeParms`.
pub(crate) fn crypt_stream(params: Object) -> Stream {
    let mut dict = Dictionary::new();
    dict.set(
        "Filter",
        Object::Array(vec![Object::Name(b"Crypt".to_vec())]),
    );
    dict.set("DecodeParms", params);
    Stream::new(dict, b"ciphertext".to_vec())
}

pub(crate) fn named(filter: &str) -> Object {
    let mut dict = Dictionary::new();
    dict.set("Name", Object::Name(filter.as_bytes().to_vec()));
    Object::Dictionary(dict)
}

/// `[<< /Name 9 0 R >>]`: the filter's name is an indirect object.
pub(crate) fn indirect_name() -> Object {
    let mut dict = Dictionary::new();
    dict.set("Name", Object::Reference((9, 0)));
    Object::Array(vec![Object::Dictionary(dict)])
}

pub(crate) fn in_array(params: Object) -> Object {
    Object::Array(vec![params])
}

/// A V4 state with these `/CF` filters and this `/StmF` default.
pub(crate) fn v4(
    filters: Vec<(&str, Arc<dyn CryptFilter>)>,
    stream_filter: &str,
) -> EncryptionState {
    v4_metadata(filters, stream_filter, true)
}

pub(crate) fn v4_metadata(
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

pub(crate) fn rc4() -> Arc<dyn CryptFilter> {
    Arc::new(Rc4CryptFilter)
}

pub(crate) fn clear() -> Arc<dyn CryptFilter> {
    Arc::new(IdentityCryptFilter)
}

/// `rc4-none-default.pdf`, but both streams name `/ClearCF` themselves, so
/// neither takes the default. pdf.js reads both pages.
pub(crate) const RC4_NONE_DEFAULT_UNUSED: &[u8] =
    include_bytes!("../../../../src/test/fixtures/pdf/rc4-none-default-unused.pdf");

/// The decoded content stream of page 1, as text.
pub(crate) fn page_one_content(pdf: &[u8]) -> String {
    let doc = Document::load_mem(pdf).unwrap();
    let page = *doc.get_pages().get(&1).unwrap();
    String::from_utf8_lossy(&doc.get_page_content(page)).into_owned()
}

/// Whether the raw bytes name an encryption dictionary. lopdf drops the
/// trailer entry as it loads, so this reads the file itself.
pub(crate) fn has_encrypt(pdf: &[u8]) -> bool {
    pdf.windows(8).any(|w| w == b"/Encrypt")
}

/// Where `needle` first ends in `haystack`, from `from` on.
pub(crate) fn end_of(haystack: &[u8], from: usize, needle: &[u8]) -> usize {
    from + find(&haystack[from..], needle).unwrap() + needle.len()
}

/// The content of each `/Type /EmbeddedFile` stream of an unencrypted file.
pub(crate) fn attachments(pdf: &[u8]) -> Vec<Vec<u8>> {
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
