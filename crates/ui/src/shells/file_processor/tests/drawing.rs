//! What the upload area and the work area draw.

use super::super::upload::UploadArea;
use super::super::work::{Work, work_area};
use super::*;

fn upload() -> Element {
    rsx! {
        UploadArea {
            label: "Select image",
            noun: "image",
            accept: "image/png",
            on_files: move |_| {},
        }
    }
}

fn working(blocks: Vec<TextBlock>) -> Page {
    page(
        |blocks: Vec<TextBlock>| {
            work_area(Work {
                source: &png("logo.png"),
                draw,
                noun: "image",
                accept: "image/png",
                placeholder: "Add an image to name it",
                blocks: Rc::from(blocks),
                on_files: Callback::new(|_| {}),
            })
        },
        blocks,
    )
}

fn blocks() -> Vec<TextBlock> {
    vec![
        TextBlock::new("Name", "logo.png".to_owned()),
        TextBlock::new("Size", "100".to_owned()).with_details("bytes".to_owned()),
    ]
}

/// The contract suite finds the area by its role and name, its input by its
/// type, and the empty state by the slot.
#[test]
fn the_upload_area_holds_the_picker_and_says_what_to_drop() {
    let page = page(|()| upload(), ());
    assert_eq!(page.attribute("aria-label"), ["Upload area"]);
    assert_eq!(page.attribute("data-slot"), ["upload-area"]);
    assert_eq!(page.attribute("accept"), ["image/png"]);
    assert_eq!(page.attribute("name"), ["image"]);
    assert!(page.attribute("type").contains(&"file".to_owned()));
    assert!(page.has_text("Drop an image here, or"), "{:?}", page.texts);
    assert!(page.has_text("Select image"), "{:?}", page.texts);
}

/// The picker is a plain button that opens a hidden input: the input is not
/// the way in that a person sees.
#[test]
fn the_picker_input_is_hidden() {
    let page = page(|()| upload(), ());
    assert!(
        page.attribute("class")
            .iter()
            .any(|class| class == "hidden")
    );
}

#[test]
fn the_input_pane_holds_the_source_and_choose_another_under_it() {
    let page = working(blocks());
    assert!(page.has_text("Source: logo.png"), "{:?}", page.texts);
    assert!(page.has_text("Choose another image"), "{:?}", page.texts);
    assert_eq!(page.attribute("name"), ["image-replace"]);
    assert_eq!(page.attribute("data-slot"), ["tool-input", "tool-output"]);
}

/// Copy is in each block's label, and nothing is downloaded.
#[test]
fn each_block_has_its_label_its_details_and_a_copy_named_for_it() {
    let page = working(blocks());
    for text in ["Name", "logo.png", "Size", "100", "· bytes"] {
        assert!(page.has_text(text), "{text}: {:?}", page.texts);
    }
    assert_eq!(
        page.attribute("aria-label"),
        ["Copy Name to clipboard", "Copy Size to clipboard"]
    );
    assert!(!page.texts.iter().any(|text| text.starts_with("Download")));
}

#[test]
fn the_output_is_marked_while_it_has_blocks() {
    assert_eq!(working(blocks()).attribute("data-has-value").len(), 3);
    assert_eq!(
        working(Vec::new()).attribute("data-has-value"),
        Vec::<String>::new()
    );
}

/// "The output's placeholder is the empty state."
#[test]
fn no_blocks_is_the_placeholder() {
    let page = working(Vec::new());
    assert!(page.has_text("Add an image to name it"), "{:?}", page.texts);
    assert!(
        page.attribute("data-slot")
            .contains(&"output-placeholder".to_owned())
    );
}
