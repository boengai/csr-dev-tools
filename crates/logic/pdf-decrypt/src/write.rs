use lopdf::{Dictionary, Document, Object};

use crate::DecryptError;

/// Writes a document lopdf decrypted as it loaded. Each stream's `/Crypt`
/// stage goes too: lopdf has applied it, and the output has no `/Encrypt`
/// to define the filter it names.
pub(crate) fn write_decrypted(mut doc: Document) -> Result<Vec<u8>, DecryptError> {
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
        Ok(filter) => vec![filter.clone()],
        Err(_) => return,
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;
    use lopdf::Stream;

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

    #[test]
    fn keeps_parameters_that_stop_short_of_the_crypt_stage() {
        // `/DecodeParms` has no entry for `/Crypt`, the second filter.
        let mut params = Dictionary::new();
        params.set("Predictor", 1);
        let params = Object::Array(vec![Object::Dictionary(params)]);
        let flate = Object::Name(b"FlateDecode".to_vec());
        let mut dict = Dictionary::new();
        dict.set(
            "Filter",
            Object::Array(vec![flate.clone(), Object::Name(b"Crypt".to_vec())]),
        );
        dict.set("DecodeParms", params.clone());
        remove_crypt_stage(&mut dict);
        assert_eq!(dict.get(b"Filter").unwrap(), &Object::Array(vec![flate]));
        assert_eq!(dict.get(b"DecodeParms").unwrap(), &params);
    }

    #[test]
    fn leaves_a_stream_without_a_crypt_stage_as_it_was() {
        let flate = Object::Name(b"FlateDecode".to_vec());
        for filter in [None, Some(flate.clone()), Some(Object::Array(vec![flate]))] {
            let mut dict = Dictionary::new();
            if let Some(filter) = filter {
                dict.set("Filter", filter);
            }
            dict.set("DecodeParms", Dictionary::new());
            let before = dict.clone();
            remove_crypt_stage(&mut dict);
            assert_eq!(dict, before);
        }
    }
}
