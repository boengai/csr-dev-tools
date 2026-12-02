use lopdf::encryption::EncryptionState;
use lopdf::xref::{XrefEntry, XrefRecovery};
use lopdf::{Document, Object, Stream};

use crate::filters::{filter_method, lopdf_decrypts};

/// Whether lopdf ran a default filter (`/StmF` or `/StrF`) it has no entry
/// for over any stream or string. It runs such a filter as RC4. A `/CFM /None`
/// one is such a filter, so it scrambles what was clear. pdf.js reads that, or
/// an undeclared one, as clear. A default nothing takes does no harm: that
/// includes a string default when every string is inside an object stream.
pub(crate) fn ran_a_default_filter_as_rc4(doc: &Document) -> bool {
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;
    use lopdf::encryption::crypt_filters::{Aes256CryptFilter, CryptFilter};
    use lopdf::{Dictionary, EncryptionVersion, Permissions};
    use std::collections::BTreeMap;
    use std::sync::Arc;

    fn aes256() -> Arc<dyn CryptFilter> {
        Arc::new(Aes256CryptFilter)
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

    #[test]
    fn reports_an_undeclared_default_at_v5() {
        // AES-256 is V5, which has crypt filters as V4 does.
        let mut doc = Document::load_mem(PLAIN).unwrap();
        let state = EncryptionState::try_from(EncryptionVersion::V5 {
            encrypt_metadata: true,
            crypt_filters: BTreeMap::from([(b"StdCF".to_vec(), aes256())]),
            file_encryption_key: &[0; 32],
            stream_filter: b"OffCF".to_vec(),
            string_filter: b"StdCF".to_vec(),
            owner_password: "owner",
            user_password: "",
            permissions: Permissions::default(),
        })
        .unwrap();
        doc.encryption_state = Some(state);
        assert!(ran_a_default_filter_as_rc4(&doc));
    }

    #[test]
    fn finds_a_string_wherever_an_object_holds_one() {
        let string = || Object::string_literal("id");
        let mut dict = Dictionary::new();
        dict.set("ID", string());
        let nested = Object::Array(vec![Object::Null, Object::Dictionary(dict.clone())]);
        for object in [
            string(),
            Object::Array(vec![string()]),
            Object::Dictionary(dict.clone()),
            Object::Stream(Stream::new(dict, Vec::new())),
            nested,
        ] {
            assert!(has_string(&object), "{object:?}");
        }
        for object in [
            Object::Null,
            Object::Name(b"id".to_vec()),
            Object::Array(vec![Object::Integer(1)]),
            Object::Stream(Stream::new(Dictionary::new(), b"(id)".to_vec())),
        ] {
            assert!(!has_string(&object), "{object:?}");
        }
    }
}
