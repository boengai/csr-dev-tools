//! The names the files are saved under, and the ZIP of them.

use super::super::made::Made;
use super::super::save::{save_one, save_zip};
use super::*;

fn paths(output: AssetsOutput) -> Vec<(String, usize)> {
    Made::new(output)
        .zip_entries()
        .into_iter()
        .map(|(path, bytes)| (path, bytes.len()))
        .collect()
}

/// `main`'s `zipEntries`: every file at its path, or its name if it has none,
/// then each text that has a path, which holds its text. A text with none is
/// not in it.
#[test]
fn the_zip_holds_every_file_then_each_text_that_has_a_path() {
    assert_eq!(
        paths(made()),
        [
            ("icons/a.png".to_owned(), 10),
            ("b.png".to_owned(), 20),
            ("manifest.json".to_owned(), 2)
        ]
    );
}

/// Two files can share a path, which `main`'s object would overwrite and
/// `logic-zip` refuses: each is kept under a path of its own.
#[test]
fn paths_that_are_taken_are_numbered_and_none_is_lost() {
    let output = AssetsOutput {
        groups: vec![
            AssetGroup {
                label: "One",
                assets: vec![icon("a.png", 1), icon("a.png", 2), icon("A.PNG", 3)],
            },
            AssetGroup {
                label: "Two",
                assets: vec![icon("x.png", 4).with_zip_path("a.png".to_owned())],
            },
        ],
        texts: vec![
            AssetText::new(TextBlock::new("Tags", "12345".to_owned()))
                .with_zip_path("a.png".to_owned()),
        ],
    };
    assert_eq!(
        paths(output),
        [
            ("a.png".to_owned(), 1),
            ("a-1.png".to_owned(), 2),
            ("A-2.PNG".to_owned(), 3),
            ("a-3.png".to_owned(), 4),
            ("a-4.png".to_owned(), 5)
        ]
    );
}

/// A path the Tool gives can climb out of the archive; the shell does not let it.
#[test]
fn a_path_that_climbs_out_of_the_archive_is_made_safe() {
    let output = AssetsOutput {
        groups: vec![AssetGroup {
            label: "Icons",
            assets: vec![
                icon("../../evil.png", 1),
                icon("x.png", 2).with_zip_path("/abs/../a\\b.png".to_owned()),
                icon("y.png", 3).with_zip_path("C:\\y.png".to_owned()),
                icon("z.png", 4).with_zip_path(String::new()),
            ],
        }],
        texts: Vec::new(),
    };
    let entries = paths(output);
    assert_eq!(
        entries,
        [
            ("file/file/evil.png".to_owned(), 1),
            ("abs/file/a_b.png".to_owned(), 2),
            ("C__y.png".to_owned(), 3),
            ("file-1".to_owned(), 4)
        ]
    );
}

/// A group with no file is left out of the result, as `main` leaves it out.
#[test]
fn a_group_with_no_file_is_left_out() {
    let made = Made::new(AssetsOutput {
        groups: vec![
            AssetGroup {
                label: "Empty",
                assets: Vec::new(),
            },
            AssetGroup {
                label: "Icons",
                assets: vec![icon("a.png", 1)],
            },
        ],
        texts: Vec::new(),
    });
    let labels: Vec<_> = made.groups().iter().map(|group| group.label).collect();
    assert_eq!(labels, ["Icons"]);
}

/// Download ZIP hands the shell's paths and the files' own bytes to the Tool's
/// archive; a failure to make or save it is a toast, not a panic.
#[test]
fn download_zip_hands_the_entries_to_the_tool_and_a_failure_is_a_toast() {
    let (mut vdom, mut run) = mount();
    vdom.in_scope(ScopeId::APP, || run.show(png("a.png")));
    answer(0, Ok(made()));
    settle(&mut vdom);
    let made = vdom.in_scope(ScopeId::APP, || run.shown().made.unwrap());
    vdom.in_scope(ScopeId::APP, || save_zip(&made, zip, "icons"));
    assert_eq!(
        zipped(),
        [[
            ("icons/a.png".to_owned(), 10),
            ("b.png".to_owned(), 20),
            ("manifest.json".to_owned(), 2)
        ]]
    );
    ZIP_FAILS.with(|fails| fails.set(true));
    vdom.in_scope(ScopeId::APP, || save_zip(&made, zip, "icons"));
    settle(&mut vdom);
    assert_eq!(zipped().len(), 2);
    assert!(
        texts().contains(&"Failed to create csr-dev-tools_icons_0.zip".to_owned()),
        "{:?}",
        texts()
    );
}

/// A card saves its file under a name that is a name, and the host's failure to
/// save is the toast.
#[test]
fn a_card_saves_its_file_under_a_safe_name() {
    let (mut vdom, _) = mount();
    vdom.in_scope(ScopeId::APP, || save_one(&icon("../x.png", 1)));
    settle(&mut vdom);
    assert!(
        texts().contains(&"Failed to download .._x.png".to_owned()),
        "{:?}",
        texts()
    );
}
