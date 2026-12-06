use std::path::Path;

use super::*;

#[test]
fn a_plain_name_is_kept() {
    assert_eq!(
        safe("csr-dev-tools_logo_1700.webp"),
        "csr-dev-tools_logo_1700.webp"
    );
}

#[test]
fn nothing_in_a_name_leaves_its_folder() {
    assert_eq!(safe("../../etc/passwd"), ".._.._etc_passwd");
    assert_eq!(safe("a\\b\\c.png"), "a_b_c.png");
    assert_eq!(safe("C:x.png"), "C_x.png");
    assert_eq!(safe("a\0b.png"), "a_b.png");
    assert_eq!(safe("a\nb.png"), "a_b.png");
    assert!(!safe("/abs/path.png").starts_with('/'));
}

#[test]
fn a_name_with_nothing_in_it_is_a_file() {
    assert_eq!(safe(""), "file");
    assert_eq!(safe("   "), "file");
    assert_eq!(safe("."), "file");
    assert_eq!(safe(".."), "file");
    assert_eq!(safe("..."), "file");
}

#[test]
fn a_long_name_is_cut_in_its_stem_and_keeps_its_extension() {
    let long = format!("{}.webp", "a".repeat(400));
    let short = safe(&long);
    assert_eq!(short.len(), MAX_NAME_BYTES);
    assert_eq!(Path::new(&short).extension(), Some("webp".as_ref()));
    // Cut between letters of more than one byte, not through one.
    let wide = format!("{}.png", "é".repeat(300));
    let short = safe(&wide);
    assert!(short.len() <= MAX_NAME_BYTES);
    assert_eq!(Path::new(&short).extension(), Some("png".as_ref()));
    // A long "extension" is cut with the rest.
    let odd = format!("a.{}", "x".repeat(400));
    assert_eq!(safe(&odd).len(), MAX_NAME_BYTES);
}

/// `main`'s `dedupeFileName`: `a.webp`, `a-1.webp`, `a-2.webp`.
#[test]
fn a_name_taken_gets_a_number_in_its_stem() {
    let mut names = Names::default();
    assert_eq!(names.claim("a.webp"), "a.webp");
    assert_eq!(names.claim("a.webp"), "a-1.webp");
    assert_eq!(names.claim("a.webp"), "a-2.webp");
    assert_eq!(names.claim("b.webp"), "b.webp");
}

#[test]
fn a_name_without_an_extension_is_numbered_at_its_end() {
    let mut names = Names::default();
    assert_eq!(names.claim("README"), "README");
    assert_eq!(names.claim("README"), "README-1");
    assert_eq!(names.claim(".hidden"), ".hidden");
    assert_eq!(names.claim(".hidden"), ".hidden-1");
}

#[test]
fn a_number_that_is_taken_is_skipped() {
    let mut names = Names::default();
    assert_eq!(names.claim("a-1.png"), "a-1.png");
    assert_eq!(names.claim("a.png"), "a.png");
    assert_eq!(names.claim("a.png"), "a-2.png");
}

/// An extractor on a case-insensitive file system would overwrite one with
/// the other.
#[test]
fn names_that_differ_in_case_are_the_same() {
    let mut names = Names::default();
    assert_eq!(names.claim("Photo.PNG"), "Photo.PNG");
    assert_eq!(names.claim("photo.png"), "photo-1.png");
}

#[test]
fn names_made_safe_can_collide_and_are_numbered() {
    let mut names = Names::default();
    assert_eq!(names.claim("a/b.png"), "a_b.png");
    assert_eq!(names.claim("a\\b.png"), "a_b-1.png");
}

#[test]
fn many_of_one_name_are_each_free_and_none_repeats() {
    let mut names = Names::default();
    let claimed: HashSet<String> = (0..2000).map(|_| names.claim("same.png")).collect();
    assert_eq!(claimed.len(), 2000);
}

#[test]
fn a_long_name_numbered_stays_within_its_limit() {
    let mut names = Names::default();
    let long = format!("{}.png", "a".repeat(400));
    let first = names.claim(&long);
    let second = names.claim(&long);
    assert_ne!(first, second);
    assert!(second.len() <= MAX_NAME_BYTES && second.ends_with("-1.png"));
}

#[test]
fn a_name_with_a_very_long_extension_numbered_stays_within_its_limit() {
    let mut names = Names::default();
    let odd = format!("a.{}", "b".repeat(MAX_NAME_BYTES - 2));
    let first = names.claim(&odd);
    let second = names.claim(&odd);
    assert_ne!(first, second);
    assert!(second.len() <= MAX_NAME_BYTES && second.ends_with("-1"));
}

#[test]
fn the_zip_is_named_for_the_tool_and_the_time() {
    assert_eq!(
        zip_name("converted", 1700),
        "csr-dev-tools_converted_1700.zip"
    );
}

/// A ZIP path keeps its folders, and `main`'s `icons/maskable/x.png` is one.
#[test]
fn a_path_keeps_its_folders() {
    let mut names = Names::default();
    assert_eq!(
        names.claim_path("icons/maskable/x.png"),
        "icons/maskable/x.png"
    );
    assert_eq!(names.claim_path("manifest.json"), "manifest.json");
}

#[test]
fn nothing_in_a_path_leaves_its_folder() {
    let mut names = Names::default();
    assert_eq!(names.claim_path("../../etc/passwd"), "file/file/etc/passwd");
    assert_eq!(names.claim_path("/abs//a.png"), "abs/a.png");
    assert_eq!(names.claim_path("a\\b/C:x.png"), "a_b/C_x.png");
    assert_eq!(names.claim_path("a\0/b.png"), "a_/b.png");
    assert_eq!(names.claim_path("./a.png"), "file/a.png");
    // `file` is a folder by now, so a file of that name is numbered.
    assert_eq!(names.claim_path(""), "file-1");
    assert_eq!(names.claim_path("///"), "file-2");
}

#[test]
fn a_path_taken_gets_a_number_in_its_name_not_its_folder() {
    let mut names = Names::default();
    assert_eq!(names.claim_path("icons/a.png"), "icons/a.png");
    assert_eq!(names.claim_path("icons/a.png"), "icons/a-1.png");
    assert_eq!(names.claim_path("ICONS/A.png"), "ICONS/A-2.png");
    // The same name in another folder is another path.
    assert_eq!(names.claim_path("other/a.png"), "other/a.png");
    assert_eq!(names.claim_path("a.png"), "a.png");
}

#[test]
fn a_deep_path_keeps_its_depth_bounded() {
    let mut names = Names::default();
    let deep = vec!["d"; 100].join("/") + "/x.png";
    let path = names.claim_path(&deep);
    assert_eq!(path.matches('/').count(), MAX_DEPTH - 1);
    assert!(path.ends_with("_x.png"), "{path}");
    let long = vec!["a".repeat(400); 20].join("/");
    assert!(names.claim_path(&long).len() <= MAX_DEPTH * (MAX_NAME_BYTES + 1));
}

/// A file and a folder of one name cannot both be extracted.
#[test]
fn a_file_and_a_folder_of_one_name_are_not_both_kept() {
    let mut names = Names::default();
    assert_eq!(names.claim_path("icons/a.png"), "icons/a.png");
    assert_eq!(names.claim_path("icons"), "icons-1");
    let mut names = Names::default();
    assert_eq!(names.claim_path("Icons"), "Icons");
    assert_eq!(names.claim_path("icons/a.png"), "icons_a.png");
    assert_eq!(names.claim_path("icons/x/b.png"), "icons_x_b.png");
}
