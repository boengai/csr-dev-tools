use super::*;

/// A file of one object after another, with the table that names them.
fn file(objects: &[&str]) -> Vec<u8> {
    let mut pdf = b"%PDF-1.7\n".to_vec();
    let mut offsets = Vec::new();
    for object in objects {
        offsets.push(pdf.len());
        pdf.extend_from_slice(object.as_bytes());
    }
    let table = pdf.len();
    pdf.extend_from_slice(format!("xref\n0 {}\n", objects.len() + 1).as_bytes());
    pdf.extend_from_slice(b"0000000000 65535 f\r\n");
    for offset in offsets {
        pdf.extend_from_slice(format!("{offset:010} 00000 n\r\n").as_bytes());
    }
    pdf.extend_from_slice(format!("trailer\n<<>>\nstartxref\n{table}\n%%EOF").as_bytes());
    pdf
}

const PAGE: &str = "1 0 obj\n<< /Type /Page /ArtBox [0 841 270 842] >>\nendobj\n";
const TURNED: &str = "1 0 obj\n<< /Type /Page /Rotate 270             >>\nendobj\n";

#[test]
fn the_placeholder_is_written_over_in_the_same_length() {
    let mut pdf = file(&[PAGE]);
    assert_eq!(write(&mut pdf, 1), Ok(()));
    assert_eq!(pdf, file(&[TURNED]));
}

#[test]
fn a_dictionary_written_with_no_spaces_is_read_too() {
    let compact = "1 0 obj\n<</Type/Page/ArtBox[0 841 90 842]>>\nendobj\n";
    let turned = "1 0 obj\n<</Type/Page/Rotate 90           >>\nendobj\n";
    let mut pdf = file(&[compact]);
    assert_eq!(write(&mut pdf, 1), Ok(()));
    assert_eq!(pdf, file(&[turned]));
}

#[test]
fn a_stream_is_never_read() {
    // Bytes of a picture that spell a placeholder.
    let picture = "2 0 obj\n<< /Length 30 >>\nstream\n/ArtBox [0 841 90 842]\nendstream\nendobj\n";
    let mut pdf = file(&[picture, PAGE]);
    assert_eq!(write(&mut pdf, 1), Ok(()));
    assert_eq!(pdf, file(&[picture, TURNED]));
}

#[test]
fn fewer_or_more_pages_than_were_to_be_turned_is_an_error() {
    assert_eq!(write(&mut file(&[PAGE]), 2), Err(Error::Failed));
    assert_eq!(write(&mut file(&[PAGE, PAGE]), 1), Err(Error::Failed));
    assert_eq!(
        write(&mut file(&["1 0 obj\n<<>>\nendobj\n"]), 1),
        Err(Error::Failed)
    );
    assert_eq!(write(&mut b"no table".to_vec(), 1), Err(Error::Failed));
}

#[test]
fn nothing_to_turn_leaves_the_file_alone() {
    let mut bytes = b"no table".to_vec();
    assert_eq!(write(&mut bytes, 0), Ok(()));
    assert_eq!(bytes, b"no table");
}

#[test]
fn the_placeholder_says_its_turn_in_its_width() {
    let rect = placeholder(Rotation::ThreeQuarters).unwrap();
    assert!((rect.right() - 270.0).abs() < f32::EPSILON);
}
