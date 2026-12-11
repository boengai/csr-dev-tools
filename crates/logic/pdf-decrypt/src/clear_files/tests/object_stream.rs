//! An AES-256 file written as qpdf and Acrobat write one.

use std::fmt::Write as _;

use lopdf::encryption::EncryptionState;
use lopdf::{Dictionary, Document, Object, Stream};

use super::build::{Method, state_for};
use crate::dictionary::find;

/// The encryption dictionary as lopdf writes it, with `/EFF /Identity`.
fn encryption_dictionary_text(state: &EncryptionState) -> Vec<u8> {
    let mut scratch = Document::with_version("1.7");
    scratch.encrypt(state).unwrap();
    let encrypt = scratch
        .trailer
        .get(b"Encrypt")
        .unwrap()
        .as_reference()
        .unwrap();
    scratch
        .get_object_mut(encrypt)
        .unwrap()
        .as_dict_mut()
        .unwrap()
        .set("EFF", Object::Name(b"Identity".to_vec()));
    let mut saved = Vec::new();
    scratch.save_to(&mut saved).unwrap();
    let start = find(&saved, b" obj").unwrap() + 4;
    saved[start..start + find(&saved[start..], b"endobj").unwrap()].to_vec()
}

/// The objects 1, 2, 3 and 7, packed in an object stream (object 4) and
/// encrypted: the offset its `/First` names, and the stream.
fn container(state: &EncryptionState, attachment: &str) -> (usize, Stream) {
    let bodies = [
        (1, "<< /Type /Catalog /Pages 2 0 R >>".to_owned()),
        (2, "<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_owned()),
        (
            3,
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 100 100] /Annots [7 0 R] >>".to_owned(),
        ),
        (
            7,
            format!(
                "<< /Type /Annot /Subtype /FileAttachment /Rect [10 10 30 30] \
                 /FS << /Type /Filespec /EF << /F {attachment} >> >> >>"
            ),
        ),
    ];
    let (mut header, mut text) = (String::new(), String::new());
    for (number, body) in &bodies {
        write!(header, "{number} {} ", text.len()).unwrap();
        text.push_str(body);
        text.push('\n');
    }
    let first = header.len();
    let mut dict = Dictionary::new();
    dict.set("Type", Object::Name(b"ObjStm".to_vec()));
    dict.set("N", i64::try_from(bodies.len()).unwrap());
    dict.set("First", i64::try_from(first).unwrap());
    let mut container = Object::Stream(Stream::new(dict, format!("{header}{text}").into_bytes()));
    lopdf::encryption::encrypt_object(state, (4, 0), &mut container).unwrap();
    (first, container.as_stream().unwrap().clone())
}

/// The cross-reference stream (object 8) over the objects at these offsets.
fn xref_stream(offsets: &[(usize, usize)], at: usize) -> Vec<u8> {
    let offset = |number: usize| {
        u32::try_from(offsets.iter().find(|(n, _)| *n == number).unwrap().1).unwrap()
    };
    // Type, then the offset (or the container) and the generation (or index).
    let rows: [(u8, u32, u16); 9] = [
        (0, 0, 65535),
        (2, 4, 0),
        (2, 4, 1),
        (2, 4, 2),
        (1, offset(4), 0),
        (1, offset(5), 0),
        (1, offset(6), 0),
        (2, 4, 3),
        (1, u32::try_from(at).unwrap(), 0),
    ];
    let table: Vec<u8> = rows
        .iter()
        .flat_map(|(kind, middle, last)| {
            [&[*kind][..], &middle.to_be_bytes(), &last.to_be_bytes()].concat()
        })
        .collect();
    let mut out = format!(
        "8 0 obj\n<< /Type /XRef /Size 9 /W [1 4 2] /Root 1 0 R /Encrypt 6 0 R /Length {} >>\nstream\n",
        table.len()
    )
    .into_bytes();
    out.extend_from_slice(&table);
    out.extend_from_slice(format!("\nendstream\nendobj\nstartxref\n{at}\n%%EOF\n").as_bytes());
    out
}

/// A cross-reference stream, and the catalog, the page and the annotation with
/// its file specification in an encrypted object stream. Only the attachment
/// (object 5) is clear, `/EFF /Identity`.
pub(super) fn object_stream_file(typed: bool, data: &[u8]) -> Vec<u8> {
    let state = state_for(Method::Aes256, Vec::new());
    let encrypt = encryption_dictionary_text(&state);
    let (first, container) = container(&state, "5 0 R");
    let kind = if typed { "/Type /EmbeddedFile " } else { "" };
    let mut out = b"%PDF-1.7\n".to_vec();
    let mut offsets = Vec::new();
    for (number, dictionary, content) in [
        (
            5,
            format!("<< {kind}/Length {} >>\nstream\n", data.len()).into_bytes(),
            data.to_vec(),
        ),
        (6, encrypt, Vec::new()),
        (
            4,
            format!(
                "<< /Type /ObjStm /N 4 /First {first} /Length {} >>\nstream\n",
                container.content.len()
            )
            .into_bytes(),
            container.content.clone(),
        ),
    ] {
        offsets.push((number, out.len()));
        out.extend_from_slice(format!("{number} 0 obj\n").as_bytes());
        out.extend_from_slice(&dictionary);
        if !content.is_empty() || number != 6 {
            out.extend_from_slice(&content);
            out.extend_from_slice(b"\nendstream");
        }
        out.extend_from_slice(b"\nendobj\n");
    }
    let at = out.len();
    out.extend_from_slice(&xref_stream(&offsets, at));
    out
}
