//! What the rewrite row says, and what a press does to the source.

use super::super::choice::tests::{after, drawn};
use super::super::kind::Compute;
use super::super::run::use_transform;
use super::*;

fn shout(source: &str) -> Rewritten {
    Rewritten {
        source: source.to_uppercase(),
        note: format!("Shouted {source}"),
    }
}

fn size(source: &str) -> String {
    format!("Size: {}", source.len())
}

const REWRITE: Rewrite = Rewrite {
    label: "Shout",
    apply: shout,
    describe: size,
};

fn done(source: &str) -> Rewritten {
    shout(source)
}

#[test]
fn the_row_names_the_output_as_the_tool_does() {
    let row = RewriteRow {
        rewrite: REWRITE,
        result_label: "Preview".to_owned(),
    };
    assert_eq!(row.label(""), "Preview");
    assert_eq!(row.initial(), "");
}

#[test]
fn a_source_no_press_made_is_described() {
    assert_eq!(note(None, "abc", size), "Size: 3");
    let other = done("xyz");
    assert_eq!(note(Some(&other), "abc", size), "Size: 3");
}

#[test]
fn a_source_that_is_the_last_rewrite_says_what_it_did() {
    let last = done("abc");
    assert_eq!(note(Some(&last), "ABC", size), "Shouted abc");
}

/// An edit after a press no longer holds its output, and a blank source says
/// nothing, whatever the last press made.
#[test]
fn an_edited_or_blank_source_drops_the_note_of_the_press() {
    let last = done("abc");
    assert_eq!(note(Some(&last), "ABCD", size), "Size: 4");
    assert_eq!(note(Some(&last), "", size), "");
    assert_eq!(note(None, " \n", size), "");
    let blank = Rewritten {
        source: String::new(),
        note: "Nothing".to_owned(),
    };
    assert_eq!(note(Some(&blank), "", size), "Nothing");
}

#[test]
fn a_press_writes_the_rewrite_of_the_source_as_it_is() {
    let source = after(|mut transform| {
        transform.replace("a".to_owned());
        let made = press(transform, shout);
        assert_eq!(made.note, "Shouted a");
    });
    assert_eq!(source, "A");
}

/// A press runs the Tool at once, not after the pause a keystroke waits for.
#[test]
fn a_press_runs_the_tool() {
    let mut vdom = VirtualDom::new(|| {
        let mut transform = use_transform(Compute::Text(|source| Ok(source.to_owned())), "", None);
        transform.replace("a".to_owned());
        press(transform, shout);
        let shown = transform.output().map(|rows| rows[0].value.clone());
        assert_eq!(shown, Ok("A".to_owned()));
        rsx! {}
    });
    vdom.rebuild_in_place();
}

fn row() -> RewriteRow {
    RewriteRow {
        rewrite: REWRITE,
        result_label: String::new(),
    }
}

/// What drawing the row over a Tool that was typed `source` sets.
fn row_texts(source: &'static str) -> Vec<String> {
    drawn(
        VirtualDom::new_with_props(
            |source: &'static str| {
                let mut transform =
                    use_transform(Compute::Text(|source| Ok(source.to_owned())), "", None);
                transform.input(source.to_owned());
                row().draw(transform)
            },
            source,
        )
        .rebuild_to_vec()
        .edits,
    )
    .1
}

/// The button is named for the rewrite, and the note shows beside it. A
/// render sets text in the order the tree is built, which is last to first.
#[test]
fn the_row_is_a_button_and_its_note() {
    assert_eq!(row_texts("abc"), ["Size: 3", "Shout"]);
}

#[test]
fn a_blank_source_has_a_row_with_no_note() {
    assert_eq!(row_texts("  "), ["Shout"]);
}
