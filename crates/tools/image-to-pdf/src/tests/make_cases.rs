//! The PDF made of the cards' files, with a stand-in for the files.

use std::future::{Future, ready};
use std::pin::pin;
use std::task::{Context, Poll, Waker};

use logic_image_pdf::{Layout, Rotation};
use ui::kits::sortable_pdf::Compiled;

use crate::make::{Image, Read, make, message};

/// A file that is there, or one the browser will not read.
struct Stand(Result<&'static [u8], &'static str>);

impl Read for Stand {
    fn read(&self) -> impl Future<Output = Result<Vec<u8>, String>> {
        ready(self.0.map(<[u8]>::to_vec).map_err(str::to_owned))
    }
}

/// A 1 × 1 grey PNG.
const PNG: &[u8] =
    b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR\0\0\0\x01\0\0\0\x01\x08\0\0\0\0\x3a\x7e\x9b\x55\
\0\0\0\x0aIDAT\x78\x9c\x63\x68\0\0\0\x82\0\x81\x77\xcd\x72\xb6\0\0\0\0IEND\xae\x42\x60\x82";

fn image(name: &str, file: Result<&'static [u8], &'static str>) -> Image<Stand> {
    Image {
        name: name.to_owned(),
        rotation: Rotation::None,
        file: Stand(file),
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
fn the_first_file_that_cannot_be_used_is_the_error() {
    let broken = run(vec![
        image("a.png", Ok(PNG)),
        image("broken.png", Ok(b"not really a png")),
        image("gone.png", Err("gone")),
    ]);
    assert_eq!(broken.err().as_deref(), Some("Failed to generate PDF"));
    let jpeg = run(vec![image("broken.jpg", Ok(b"not really a jpg"))]);
    assert_eq!(jpeg.err().as_deref(), Some("SOI not found in JPEG"));
    let gone = run(vec![image("gone.png", Err("gone"))]);
    assert_eq!(gone.err().as_deref(), Some("gone"));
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
    let gone = run(vec![image("a.png", Ok(PNG)), image("gone.png", Err("gone"))]);
    assert_eq!(gone.err().as_deref(), Some("gone"));
}
