//! What the file's encryption dictionary says, which lopdf does not keep.

use std::collections::BTreeSet;

use lopdf::xref::XrefEntry;
use lopdf::{Dictionary, Document, Object, ObjectStream, Stream};

/// The `/CF` filters of method `/None`, which leaves a stream's bytes as they
/// are (pdf.js reads them clear). lopdf leaves them out of its filter table.
pub(crate) fn none_filters(dictionary: Option<&Dictionary>) -> BTreeSet<Vec<u8>> {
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
pub(crate) fn encryption_dictionary(bytes: &[u8], doc: &Document) -> Option<Dictionary> {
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
    dict.set("First", i64::try_from(index.len()).ok()?);
    let wrapped = Stream::new(dict, [index.as_bytes(), body].concat());
    let mut objects = ObjectStream::new(&wrapped).ok()?.objects;
    match objects.remove(&(id, 0))? {
        Object::Dictionary(dict) => Some(dict),
        _ => None,
    }
}

pub(crate) fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack
        .windows(needle.len())
        .position(|window| window == needle)
}
