//! The PDF made of the cards' files, with a stand-in for the files.

use std::future::{Future, ready};
use std::pin::pin;
use std::task::{Context, Poll, Waker};

use logic_image_pdf::{Layout, Rotation};
use ui::kits::sortable_pdf::Compiled;

use crate::make::{Image, Read, make, message};

/// A file that is there, or one the browser will not read, and whether the
/// browser decodes it when it is a JPEG.
struct Stand {
    file: Result<&'static [u8], &'static str>,
    decodes: bool,
}

impl Read for Stand {
    fn read(&self) -> impl Future<Output = Result<Vec<u8>, String>> {
        ready(self.file.map(<[u8]>::to_vec).map_err(str::to_owned))
    }

    fn decodes_jpeg(&self, _: &[u8]) -> impl Future<Output = bool> {
        ready(self.decodes)
    }
}

/// A 1 × 1 grey JPEG: a frame, a scan header and one byte of scan data.
const JPEG: &[u8] = b"\xff\xd8\xff\xc0\0\x0b\x08\0\x01\0\x01\x01\x01\x11\0\
\xff\xda\0\x08\x01\x01\0\0\x3f\0\x7f\xff\xd9";

/// A 1 × 1 grey PNG.
const PNG: &[u8] =
    b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR\0\0\0\x01\0\0\0\x01\x08\0\0\0\0\x3a\x7e\x9b\x55\
\0\0\0\x0aIDAT\x78\x9c\x63\x68\0\0\0\x82\0\x81\x77\xcd\x72\xb6\0\0\0\0IEND\xae\x42\x60\x82";

fn image(name: &str, file: Result<&'static [u8], &'static str>) -> Image<Stand> {
    Image {
        name: name.to_owned(),
        rotation: Rotation::None,
        file: Stand {
            file,
            decodes: true,
        },
    }
}

/// A file whose data the browser's decoder refuses.
fn undecodable(name: &str, file: &'static [u8]) -> Image<Stand> {
    Image {
        file: Stand {
            file: Ok(file),
            decodes: false,
        },
        ..image(name, Ok(file))
    }
}

/// The stand-in never waits, so one poll ends the run.
fn run(images: Vec<Image<Stand>>) -> Result<Compiled, String> {
    let mut context = Context::from_waker(Waker::noop());
    match pin!(make(images, Layout::OnePerPage)).poll(&mut context) {
        Poll::Ready(made) => made,
        Poll::Pending => Err("still waiting".to_owned()),
    }
}

#[test]
fn the_images_make_a_pdf_with_nothing_skipped() {
    let made = run(vec![image("a.png", Ok(PNG)), image("b.PNG", Ok(PNG))]).unwrap();
    assert!(made.bytes.as_slice().starts_with(b"%PDF-"));
    assert_eq!(made.skipped, Vec::<String>::new());
}

#[test]
fn a_file_of_another_kind_is_skipped_by_name() {
    let made = run(vec![image("a.png", Ok(PNG)), image("b.webp", Ok(PNG))]).unwrap();
    assert!(made.bytes.as_slice().starts_with(b"%PDF-"));
    assert_eq!(made.skipped, ["b.webp"]);
}

#[test]
fn a_file_the_browser_will_not_read_says_the_browsers_message() {
    let thrown = platform::Error::Browser {
        call: "Blob.arrayBuffer",
        message: "NotReadableError: The requested file could not be read.".to_owned(),
    };
    assert_eq!(message(&thrown), "The requested file could not be read.");
    assert_eq!(
        message(&platform::Error::Unsupported),
        "Failed to generate PDF"
    );
}

#[test]
fn a_broken_file_is_skipped_by_name_and_the_others_still_convert() {
    let made = run(vec![
        image("a.png", Ok(PNG)),
        image("broken.png", Ok(b"not really a png")),
        image("broken.jpg", Ok(b"not really a jpg")),
        image("cut.png", Ok(&PNG[..20])),
        image("b.png", Ok(PNG)),
    ])
    .unwrap();
    assert!(made.bytes.as_slice().starts_with(b"%PDF-"));
    assert_eq!(made.skipped, ["broken.png", "broken.jpg", "cut.png"]);
}

#[test]
fn when_every_file_is_broken_there_is_no_pdf_and_only_the_names_remain() {
    let made = run(vec![image("broken.png", Ok(b"not really a png"))]).unwrap();
    assert!(made.bytes.is_empty());
    assert_eq!(made.skipped, ["broken.png"]);
}

#[test]
fn a_file_that_cannot_be_read_still_fails_the_whole_pdf() {
    let gone = run(vec![
        image("a.png", Ok(PNG)),
        image("gone.png", Err("gone")),
    ]);
    assert_eq!(gone.err().as_deref(), Some("gone"));
}

#[test]
fn a_jpeg_the_browser_decodes_is_in_the_pdf() {
    let made = run(vec![image("a.jpg", Ok(JPEG)), image("b.JPEG", Ok(JPEG))]).unwrap();
    assert!(made.bytes.as_slice().starts_with(b"%PDF-"));
    assert_eq!(made.skipped, Vec::<String>::new());
}

#[test]
fn a_jpeg_whose_data_the_browser_cannot_decode_is_skipped_and_the_others_convert() {
    let made = run(vec![
        image("a.jpg", Ok(JPEG)),
        undecodable("cut.jpg", JPEG),
        image("b.png", Ok(PNG)),
    ])
    .unwrap();
    assert!(made.bytes.as_slice().starts_with(b"%PDF-"));
    assert_eq!(made.skipped, ["cut.jpg"]);
    let only = run(vec![undecodable("cut.jpg", JPEG)]).unwrap();
    assert!(only.bytes.is_empty());
    assert_eq!(only.skipped, ["cut.jpg"]);
}

#[test]
fn a_png_is_not_asked_of_the_jpeg_decoder() {
    let made = run(vec![undecodable("a.png", PNG)]).unwrap();
    assert!(made.bytes.as_slice().starts_with(b"%PDF-"));
    assert_eq!(made.skipped, Vec::<String>::new());
}
