use std::collections::BTreeSet;

use lopdf::{Dictionary, Document, Object};

use crate::filters::{default_stream_method, method_of};

/// Whether lopdf decrypted an embedded file with another method than `/EFF`
/// asks for. lopdf never reads `/EFF`: it runs the `/StmF` default on an
/// embedded file with no `/Crypt` filter of its own, which scrambles or empties
/// a clear one. pdf.js applies `/EFF` to a `/Type /EmbeddedFile` stream.
/// Reported too when the dictionary can't be read, so `/EFF` is unknown.
pub(crate) fn has_embedded_file_decrypted_with_wrong_filter(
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;
    use lopdf::Stream;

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

    #[test]
    fn passes_a_file_with_no_embedded_file_to_take_eff() {
        let mut doc = Document::load_mem(PLAIN).unwrap();
        doc.encryption_state = Some(v4(vec![("StdCF", rc4())], "StdCF"));
        // Page content is a stream, but no embedded file, so an `/EFF` that
        // can't be read does not matter.
        let none = BTreeSet::new();
        assert!(!has_embedded_file_decrypted_with_wrong_filter(
            &doc, None, &none
        ));
        // Nor does it for an embedded file that names its own filter.
        let mut stream = crypt_stream(Object::Null);
        stream
            .dict
            .set("Type", Object::Name(b"EmbeddedFile".to_vec()));
        doc.add_object(stream);
        assert!(!has_embedded_file_decrypted_with_wrong_filter(
            &doc, None, &none
        ));
    }
}
