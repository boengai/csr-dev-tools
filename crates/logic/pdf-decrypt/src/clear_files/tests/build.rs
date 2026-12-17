//! Encrypted files with an attachment `/EFF` leaves clear, built to order.

use std::sync::Arc;

use lopdf::encryption::EncryptionState;
use lopdf::encryption::crypt_filters::{Aes128CryptFilter, Aes256CryptFilter, CryptFilter};
use lopdf::{
    Dictionary, Document, EncryptionVersion, Object, ObjectId, Permissions, Stream, dictionary,
};

use crate::testing::*;

#[derive(Clone, Copy, Debug)]
pub(super) enum Method {
    Rc4,
    Aes128,
    Aes256,
}

pub(super) const METHODS: [Method; 3] = [Method::Rc4, Method::Aes128, Method::Aes256];

/// The `/CF` filter named `StdCF`, and the state: `/StmF` and `/StrF` use it.
pub(super) fn state_for(
    method: Method,
    extra: Vec<(&str, Arc<dyn CryptFilter>)>,
) -> EncryptionState {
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

pub(super) const MOD_DATE: &str = "D:20240101000000Z";

/// The `/ModDate` of the attachment's `/Params`, in an unencrypted file.
pub(super) fn mod_date(pdf: &[u8]) -> Vec<u8> {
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
pub(super) struct Build {
    pub(super) method: Method,
    /// Further `/CF` filters.
    pub(super) extra: Vec<(&'static str, Arc<dyn CryptFilter>)>,
    /// The `/EFF` entry, if any.
    pub(super) eff: Option<&'static str>,
    /// Whether the attachment says `/Type /EmbeddedFile`.
    pub(super) typed: bool,
}

impl Build {
    pub(super) fn clear(method: Method) -> Build {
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
pub(super) fn with_clear_attachment(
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
    let annotation = doc.add_object(dictionary! {
        "Type" => "Annot",
        "Subtype" => "FileAttachment",
        "Rect" => vec![10.into(), 10.into(), 30.into(), 30.into()],
        "FS" => dictionary! {
            "Type" => "Filespec",
            "EF" => dictionary! { "F" => attachment }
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
        dictionary! { "ModDate" => Object::string_literal(MOD_DATE) },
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

pub(super) fn no_tweak(_: &mut Document, _: ObjectId) {}

/// Bytes of every kind, `length` of them.
pub(super) fn attachment_bytes(length: usize) -> Vec<u8> {
    (0..length)
        .map(|i| u8::try_from((i * 7 + 3) % 256).unwrap())
        .collect()
}

/// What AES (or RC4) makes of `"secret"` with the file's key, as an attachment
/// the file holds clear.
pub(super) fn ciphertext_of_secret(state: &EncryptionState, id: ObjectId) -> Vec<u8> {
    let mut object = Object::Stream(Stream::new(Dictionary::new(), b"secret".to_vec()));
    lopdf::encryption::encrypt_object(state, id, &mut object).unwrap();
    object.as_stream().unwrap().content.clone()
}

/// Adds a second clear attachment holding `data` to the file specification
/// that has the first.
pub(super) fn add_second_attachment(doc: &mut Document, data: &[u8]) -> ObjectId {
    let second = doc.add_object(Stream::new(
        dictionary! { "Type" => "EmbeddedFile" },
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
