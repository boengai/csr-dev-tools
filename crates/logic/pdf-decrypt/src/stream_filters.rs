use std::collections::BTreeSet;

use lopdf::encryption::EncryptionState;
use lopdf::xref::{XrefEntry, XrefRecovery};
use lopdf::{Document, Object, Stream};

use crate::filters::{IDENTITY, default_stream_method, lopdf_decrypts, named_method};

/// Whether lopdf decrypted any stream with a crypt filter other than its own.
/// A file that was not encrypted was not decrypted, so nothing changed.
/// Object streams are never written (lopdf saves their objects one by one).
pub(crate) fn has_stream_decrypted_with_wrong_filter(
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
pub(crate) fn has_object_stream_lopdf_cannot_unpack(doc: &Document) -> bool {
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;
    use lopdf::Dictionary;

    /// [`decrypted_with_wrong_filter`] in a file with no `/None` filter.
    fn flagged(stream: &Stream, state: &EncryptionState) -> bool {
        decrypted_with_wrong_filter(stream, state, &BTreeSet::new())
    }

    fn has_flagged_stream(doc: &Document) -> bool {
        has_stream_decrypted_with_wrong_filter(doc, &BTreeSet::new())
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
    fn flags_skipped_metadata_whose_parameters_are_a_dictionary() {
        // The form lopdf reads, but it skips this stream, so StdCF stays on it.
        let clear_metadata = v4_metadata(vec![("StdCF", rc4())], "StdCF", false);
        let mut stream = crypt_stream(named("StdCF"));
        stream.dict.set("Type", Object::Name(b"Metadata".to_vec()));
        assert!(flagged(&stream, &clear_metadata));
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
}
