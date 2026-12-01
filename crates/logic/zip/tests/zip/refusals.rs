//! What `zip_store` refuses, what it keeps although it looks odd, and the
//! messages of its errors.

use super::reader;

use logic_zip::{ZipError, ZipTime, zip_store};

fn noon() -> ZipTime {
    ZipTime::new(2026, 12, 2, 12, 34, 56).unwrap()
}

fn names(entries: &[reader::Entry]) -> Vec<&str> {
    entries.iter().map(|entry| entry.name.as_str()).collect()
}

#[test]
fn a_path_that_cannot_be_a_zip_path_is_refused() {
    for path in [
        "",
        "/",
        "/a.txt",
        "a/",
        "a//b.txt",
        "./a.txt",
        "a/./b.txt",
        "../a.txt",
        "a/../b.txt",
        "a/..",
        "a\\",
        "a\\b.txt",
        "a/b\\",
        "\\",
        "a\0b.txt",
        "a\0",
        "\0",
    ] {
        assert_eq!(
            zip_store(&[("ok.txt", b"".as_slice()), (path, b"")], noon()),
            Err(ZipError::InvalidPath(path.to_owned())),
            "{path:?}"
        );
    }
}

#[test]
fn names_that_only_look_odd_are_kept() {
    let zip = zip_store(
        &[
            (".hidden", b"h".as_slice()),
            ("a..b", b"b"),
            ("my photo.final.png", b"p"),
            ("a b/c d.txt", b"c"),
            ("...", b"d"),
        ],
        noon(),
    )
    .unwrap();
    assert_eq!(
        names(&reader::read(&zip).unwrap()),
        [
            ".hidden",
            "a..b",
            "my photo.final.png",
            "a b/",
            "a b/c d.txt",
            "..."
        ]
    );
}

#[test]
fn a_path_given_twice_is_refused_wherever_the_copies_are() {
    let twice = [("a.txt", b"1".as_slice()), ("b.txt", b"2"), ("a.txt", b"3")];
    assert_eq!(
        zip_store(&twice, noon()),
        Err(ZipError::DuplicatePath("a.txt".to_owned()))
    );
    let next_to = [("d/a.txt", b"1".as_slice()), ("d/a.txt", b"2")];
    assert_eq!(
        zip_store(&next_to, noon()),
        Err(ZipError::DuplicatePath("d/a.txt".to_owned()))
    );
}

#[test]
fn errors_say_what_is_wrong() {
    assert_eq!(
        ZipError::InvalidTime.to_string(),
        "The time is outside what a ZIP archive can hold"
    );
    assert_eq!(
        ZipError::InvalidPath("a//b".to_owned()).to_string(),
        r#""a//b" is not a path a ZIP archive can hold"#
    );
    assert_eq!(
        ZipError::DuplicatePath("a".to_owned()).to_string(),
        r#""a" is in the archive twice"#
    );
    assert_eq!(
        ZipError::Write("disk full".to_owned()).to_string(),
        "Could not write the ZIP archive: disk full"
    );
}

#[test]
fn past_65535_entries_the_archive_is_zip64_and_the_crates_reader_opens_all_of_them() {
    let entries: Vec<(String, [u8; 0])> = (0..65_536).map(|i| (format!("f{i}"), [])).collect();
    let zip = zip_store(&entries, noon()).unwrap();
    assert!(
        reader::read(&zip).is_err(),
        "the plain layout cannot count 65,536 entries"
    );
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(zip)).unwrap();
    assert_eq!(archive.len(), 65_536);
    assert_eq!(archive.by_index(65_535).unwrap().name().unwrap(), "f65535");
}
