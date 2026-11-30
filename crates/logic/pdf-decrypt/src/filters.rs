//! What a crypt filter does to bytes, and which one lopdf applies.

use std::collections::BTreeSet;

use lopdf::encryption::EncryptionState;
use lopdf::{Dictionary, Object, Stream};

pub(crate) const IDENTITY: &[u8] = b"Identity";

/// lopdf leaves a cross-reference stream as it is, and a metadata stream
/// too when the file keeps its metadata clear (`/EncryptMetadata false`).
pub(crate) fn lopdf_decrypts(stream: &Stream, state: &EncryptionState) -> bool {
    !stream.dict.has_type(b"XRef")
        && (state.encrypt_metadata() || !stream.dict.has_type(b"Metadata"))
}

/// What a crypt filter a stream names does to the bytes: its method (`/CFM`,
/// Identity when absent). Filters with one method give the same bytes, since
/// all use the file key. `None` for a name missing from `/CF`, the empty
/// name included: only an empty default means Identity.
pub(crate) fn filter_method<'a>(state: &'a EncryptionState, name: &[u8]) -> Option<&'a [u8]> {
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
pub(crate) fn default_stream_method(state: &EncryptionState) -> Option<&[u8]> {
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
pub(crate) fn method_of<'a>(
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
pub(crate) fn named_method<'a>(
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    #[test]
    fn skips_cross_references_always_and_metadata_only_when_kept_clear() {
        for encrypt_metadata in [true, false] {
            let state = v4_metadata(vec![("StdCF", rc4())], "StdCF", encrypt_metadata);
            let typed = |kind: &str| {
                let mut stream = Stream::new(Dictionary::new(), b"x".to_vec());
                stream
                    .dict
                    .set("Type", Object::Name(kind.as_bytes().to_vec()));
                stream
            };
            assert!(lopdf_decrypts(&typed("XObject"), &state));
            assert!(!lopdf_decrypts(&typed("XRef"), &state));
            assert_eq!(lopdf_decrypts(&typed("Metadata"), &state), encrypt_metadata);
        }
    }
}
