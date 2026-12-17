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
        "C:",
        "C:x.png",
        "c:/x.png",
        "a/C:x.png",
        "z:",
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

#[test]
fn a_colon_is_kept_unless_a_letter_makes_it_a_drive() {
    let zip = zip_store(
        &[
            ("12:30 notes.png", b"1".as_slice()),
            ("a/1:c.txt", b"2"),
            (":x", b"3"),
            ("ab:c", b"4"),
        ],
        noon(),
    )
    .unwrap();
    assert_eq!(
        names(&reader::read(&zip).unwrap()),
        ["12:30 notes.png", "a/", "a/1:c.txt", ":x", "ab:c"]
    );
}

#[test]
fn a_path_of_up_to_4096_bytes_is_kept_and_a_longer_one_is_refused() {
    let at_the_limit = format!("{}/{}", "d".repeat(2000), "f".repeat(4096 - 2001));
    assert_eq!(at_the_limit.len(), 4096);
    assert!(zip_store(&[(at_the_limit.as_str(), b"".as_slice())], noon()).is_ok());
    let over = format!("{at_the_limit}f");
    assert_eq!(
        zip_store(&[(over.as_str(), b"".as_slice())], noon()),
        Err(ZipError::InvalidPath(over.clone()))
    );
    // Four bytes to a character: the limit counts bytes, not characters.
    let wide = "日".repeat(1366);
    assert_eq!(wide.len(), 4098);
    assert!(zip_store(&[(wide.as_str(), b"".as_slice())], noon()).is_err());
}

#[test]
fn deep_nesting_cannot_make_an_archive_grow_with_the_square_of_its_depth() {
    let deep = "a/".repeat(2047) + "f";
    let zip = zip_store(&[(deep.as_str(), b"".as_slice())], noon()).unwrap();
    assert!(zip.len() < 20_000_000, "{} bytes", zip.len());
    let too_deep = "a/".repeat(8191) + "f";
    assert!(zip_store(&[(too_deep.as_str(), b"".as_slice())], noon()).is_err());
}
