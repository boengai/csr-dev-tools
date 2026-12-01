//! The archive `zip_store` writes, read back by a strict reader that does not
//! use the `zip` crate (`reader.rs`) and by the crate's own reader.
//! The first two tests are the cases of React's `src/utils/zip.dom.spec.tsx`
//! on `main`, with the same entries and the same expectations.

use super::reader;
use std::io::Read;

use logic_zip::{ZipError, ZipTime, zip_store};

fn noon() -> ZipTime {
    ZipTime::new(2026, 12, 2, 12, 34, 56).unwrap()
}

fn read(bytes: &[u8]) -> Vec<reader::Entry> {
    reader::read(bytes).unwrap_or_else(|why| panic!("not a plain store archive: {why}"))
}

fn names(entries: &[reader::Entry]) -> Vec<&str> {
    entries.iter().map(|entry| entry.name.as_str()).collect()
}

#[test]
fn returns_a_zip_containing_the_given_entry() {
    let zip = zip_store(&[("a.txt", b"hi".as_slice())], noon()).unwrap();
    let entries = read(&zip);
    assert_eq!(names(&entries), ["a.txt"]);
    assert_eq!(entries[0].data, b"hi");
}

#[test]
fn preserves_slash_nested_paths_and_takes_text_as_bytes() {
    let zip = zip_store(
        &[
            ("icons/icon-192.png", vec![0x89, 0x50, 0x4e, 0x47]),
            ("manifest.json", br#"{"name":"test"}"#.to_vec()),
        ],
        noon(),
    )
    .unwrap();

    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(zip)).unwrap();
    let mut files = Vec::new();
    for index in 0..archive.len() {
        let file = archive.by_index(index).unwrap();
        if !file.is_dir() {
            files.push(file.name().unwrap().into_owned());
        }
    }
    files.sort();
    assert_eq!(files, ["icons/icon-192.png", "manifest.json"]);

    let mut manifest = String::new();
    archive
        .by_name("manifest.json")
        .unwrap()
        .read_to_string(&mut manifest)
        .unwrap();
    assert_eq!(manifest, r#"{"name":"test"}"#);
}

#[test]
fn takes_owned_and_borrowed_entries() {
    let owned = vec![("a.txt".to_owned(), vec![1, 2, 3])];
    let borrowed = [("a.txt", [1_u8, 2, 3].as_slice())];
    assert_eq!(zip_store(&owned, noon()), zip_store(&borrowed, noon()));
}

#[test]
fn an_empty_list_is_an_empty_archive() {
    let zip = zip_store::<&str, &[u8]>(&[], noon()).unwrap();
    assert_eq!(zip.len(), 22, "just the end record");
    assert_eq!(read(&zip), []);
}

#[test]
fn every_entry_is_stored_not_compressed() {
    let zeros = vec![0_u8; 10_000];
    let zip = zip_store(
        &[("zeros.bin", zeros.clone()), ("dir/empty", Vec::new())],
        noon(),
    )
    .unwrap();
    let entries = read(&zip);
    assert!(
        entries.iter().all(|entry| entry.method == 0),
        "a method other than store"
    );
    assert!(
        zip.len() > zeros.len(),
        "10,000 zeros shrank: {} bytes",
        zip.len()
    );
    assert_eq!(entries[0].data, zeros);
    assert_eq!(entries[0].crc, reader::crc32(&zeros));
}

#[test]
fn every_byte_value_survives() {
    let bytes: Vec<u8> = (0..=255).collect();
    let zip = zip_store(&[("bytes.bin", bytes.clone())], noon()).unwrap();
    assert_eq!(read(&zip)[0].data, bytes);
}

#[test]
fn entries_keep_their_order_and_a_folder_comes_once_before_its_first_file() {
    let zip = zip_store(
        &[
            ("manifest.json", b"m".as_slice()),
            ("ios-splash/a.png", b"a"),
            ("icons/maskable/m.png", b"m"),
            ("icons/i.png", b"i"),
            ("ios-splash/deep/er/b.png", b"b"),
            ("icons/maskable/n.png", b"n"),
        ],
        noon(),
    )
    .unwrap();
    let entries = read(&zip);
    assert_eq!(
        names(&entries),
        [
            "manifest.json",
            "ios-splash/",
            "ios-splash/a.png",
            "icons/",
            "icons/maskable/",
            "icons/maskable/m.png",
            "icons/i.png",
            "ios-splash/deep/",
            "ios-splash/deep/er/",
            "ios-splash/deep/er/b.png",
            "icons/maskable/n.png",
        ]
    );
    for entry in entries.iter().filter(|entry| entry.is_folder()) {
        assert!(entry.data.is_empty(), "{} holds data", entry.name);
        assert_eq!(entry.crc, 0);
    }
}

#[test]
fn a_file_and_a_folder_may_share_a_name_without_the_slash() {
    let zip = zip_store(&[("icons", b"f".as_slice()), ("icons/a.png", b"a")], noon()).unwrap();
    assert_eq!(names(&read(&zip)), ["icons", "icons/", "icons/a.png"]);
}

#[test]
fn names_that_are_not_ascii_are_utf8() {
    let zip = zip_store(
        &[
            ("naïve/日本語.txt", b"x".as_slice()),
            ("emoji 🎉.png", b"y"),
        ],
        noon(),
    )
    .unwrap();
    assert_eq!(
        names(&read(&zip)),
        ["naïve/", "naïve/日本語.txt", "emoji 🎉.png"]
    );
    let archive = zip::ZipArchive::new(std::io::Cursor::new(zip)).unwrap();
    let mut names: Vec<String> = archive
        .file_names()
        .map(|name| name.unwrap().into_owned())
        .collect();
    names.sort();
    assert_eq!(names, ["emoji 🎉.png", "naïve/", "naïve/日本語.txt"]);
}

#[test]
fn every_entry_has_the_one_time_given_and_the_crates_reader_agrees() {
    let time = ZipTime::new(2026, 12, 2, 12, 34, 57).unwrap();
    let zip = zip_store(&[("a/b.txt", b"b".as_slice()), ("c.txt", b"c")], time).unwrap();
    for entry in read(&zip) {
        assert_eq!(
            entry.stamp(),
            ((2026, 12, 2), (12, 34, 56)),
            "{}",
            entry.name
        );
    }
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(zip)).unwrap();
    for index in 0..archive.len() {
        let file = archive.by_index(index).unwrap();
        assert_eq!(file.compression(), zip::CompressionMethod::Stored);
        let modified = file.last_modified().unwrap();
        assert_eq!(
            (modified.year(), modified.month(), modified.day()),
            (2026, 12, 2)
        );
        assert_eq!(
            (modified.hour(), modified.minute(), modified.second()),
            (12, 34, 56)
        );
    }
}

#[test]
fn the_same_list_and_time_write_the_same_bytes() {
    let entries = [("a/b.txt", b"b".as_slice()), ("c.txt", b"c")];
    assert_eq!(zip_store(&entries, noon()), zip_store(&entries, noon()));
}

#[test]
fn a_different_time_changes_the_bytes() {
    let entries = [("a.txt", b"a".as_slice())];
    let later = ZipTime::new(2026, 12, 2, 12, 34, 58).unwrap();
    assert_ne!(zip_store(&entries, noon()), zip_store(&entries, later));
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
        names(&read(&zip)),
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
