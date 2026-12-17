use std::collections::{BTreeSet, HashSet};

use lopdf::{Dictionary, Document, Object, ObjectId, Stream};

use crate::filters::{IDENTITY, default_stream_method, method_of};

/// What lopdf did to the embedded files of a file.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum EmbeddedFiles {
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
pub(crate) fn embedded_files(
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
        for (key, value) in dict {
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
    use crate::dictionary::none_filters;
    use crate::testing::*;
    use lopdf::{Stream, dictionary};

    /// A document with this `/StmF` default and an embedded file, whose id it
    /// gives.
    fn with_embedded_file(stream_filter: &str) -> (Document, ObjectId) {
        let mut doc = Document::load_mem(PLAIN).unwrap();
        doc.encryption_state = Some(v4(vec![("StdCF", rc4())], stream_filter));
        let mut stream = Stream::new(Dictionary::new(), b"x".to_vec());
        stream
            .dict
            .set("Type", Object::Name(b"EmbeddedFile".to_vec()));
        let id = doc.add_object(stream);
        (doc, id)
    }

    /// What is made of an embedded file under this `/StmF` default and
    /// encryption dictionary.
    fn embedded_under(stream_filter: &str, dictionary: Option<&Dictionary>) -> EmbeddedFiles {
        let (doc, _) = with_embedded_file(stream_filter);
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
            let (doc, id) = with_embedded_file("StdCF");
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

    #[test]
    fn passes_a_file_with_no_embedded_file_to_take_eff() {
        let mut doc = Document::load_mem(PLAIN).unwrap();
        doc.encryption_state = Some(v4(vec![("StdCF", rc4())], "StdCF"));
        // Page content is a stream, but no embedded file, so an `/EFF` that
        // can't be read does not matter.
        let none = BTreeSet::new();
        assert_eq!(embedded_files(&doc, None, &none), EmbeddedFiles::AsAsked);
        // Nor does it for an embedded file that names its own filter.
        let mut stream = crypt_stream(Object::Null);
        stream
            .dict
            .set("Type", Object::Name(b"EmbeddedFile".to_vec()));
        doc.add_object(stream);
        assert_eq!(embedded_files(&doc, None, &none), EmbeddedFiles::AsAsked);
    }

    #[test]
    fn finds_the_streams_ef_and_rf_entries_reach() {
        let mut doc = Document::new();
        // Ids the document does not give out itself.
        let [first, second, third, fourth] = [(101, 0), (102, 0), (103, 0), (104, 0)];
        // `/EF` direct, `/EF` as a reference, and `/RF` with its array a reference.
        let ef_object = doc.add_object(dictionary! { "F" => second });
        // A name in the array may be a reference too: it is no stream.
        let name = doc.add_object(Object::string_literal("name"));
        let list = doc.add_object(vec![
            Object::string_literal("name"),
            Object::Reference(third),
            Object::Reference(name),
            Object::Reference(third),
        ]);
        doc.add_object(dictionary! {
            "EF" => dictionary! { "F" => first },
            "Nested" => vec![Object::Dictionary(dictionary! {
                "EF" => ef_object,
                "RF" => dictionary! { "F" => list }
            })]
        });
        // A key that merely has a reference is not one.
        doc.add_object(dictionary! { "Other" => dictionary! { "F" => fourth } });
        // Nor is a resource that happens to be named `EF`.
        doc.add_object(dictionary! { "EF" => dictionary! { "OCGs" => fourth } });
        // A stream's dictionary can hold the file specification too.
        let fifth = (105, 0);
        doc.add_object(Stream::new(
            dictionary! { "EF" => dictionary! { "UF" => fifth } },
            b"x".to_vec(),
        ));
        assert_eq!(
            reached_as_embedded_files(&doc),
            BTreeSet::from([first, second, third, fifth])
        );
    }

    #[test]
    fn excuses_an_entry_that_reaches_a_null_object() {
        // The file holds the object as `null`: no attachment was lost. An
        // object the document doesn't hold at all may be one lopdf dropped.
        let (mut doc, id) = with_embedded_file("StdCF");
        let null = doc.add_object(Object::Null);
        doc.add_object(dictionary! {
            "EF" => dictionary! { "F" => id, "UF" => null }
        });
        let dictionary = with_eff("Identity");
        let embedded = embedded_files(&doc, Some(&dictionary), &BTreeSet::new());
        assert_eq!(embedded, EmbeddedFiles::Clear(BTreeSet::from([id])));
        doc.add_object(dictionary! { "EF" => dictionary! { "F" => (200, 0) } });
        let embedded = embedded_files(&doc, Some(&dictionary), &BTreeSet::new());
        assert_eq!(embedded, EmbeddedFiles::Refused);
    }
}
