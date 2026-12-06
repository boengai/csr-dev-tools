//! Files that are too large, are not images or cannot be decoded, and results
//! of the Tool that are endless: none panics or hangs, none is read or shown in
//! full, and each says what `main` says.

use super::super::limits::{DEFAULT_ERROR, MAX_ASSETS, MAX_BYTES, MAX_TEXTS, within};
use super::*;
use crate::shells::file_processor::intake::{MAX_FILE_BYTES, TOO_LARGE};

fn assets(count: usize) -> AssetsOutput {
    AssetsOutput {
        groups: vec![AssetGroup {
            label: "Icons",
            assets: (0..count).map(|n| icon(&format!("{n}.png"), 0)).collect(),
        }],
        texts: Vec::new(),
    }
}

#[test]
fn a_file_the_tool_does_not_take_is_a_toast_and_is_not_read() {
    let (mut vdom, mut run) = mount();
    let refused = vdom.in_scope(ScopeId::APP, || run.ask("notes.txt", "text/plain", 10));
    settle(&mut vdom);
    assert_eq!(refused, None);
    assert!(
        texts().contains(&"Not an image".to_owned()),
        "{:?}",
        texts()
    );
    assert_eq!(runs(), Vec::new());
}

/// `main`'s `validate` holds a drop to `image/*`, where the picker offers four
/// types: an image of another type is read, and the browser decodes it or not.
#[test]
fn a_drop_is_held_to_validate_and_a_pick_to_accept_when_there_is_none() {
    let (vdom, mut run) = mount();
    vdom.in_scope(ScopeId::APP, || {
        assert_eq!(run.ask("a.gif", "image/gif", 10), Some(1));
        assert_eq!(run.ask("a.txt", "text/plain", 10), None);
    });
    let (vdom, mut run) = mount_with(AssetsProps {
        validate: None,
        ..tool()
    });
    vdom.in_scope(ScopeId::APP, || {
        assert_eq!(run.ask("a.gif", "image/gif", 10), None);
        assert_eq!(run.ask("a.png", "image/png", 10), Some(1));
    });
}

/// A file past the most the shell reads is a toast, and nothing is read of it,
/// so what is shown stays and no ticket is spent on it.
#[test]
fn a_file_that_is_too_large_is_a_toast_and_is_never_read() {
    let (mut vdom, mut run) = mount();
    let (huge, at_limit) = vdom.in_scope(ScopeId::APP, || {
        (
            run.ask("big.png", "image/png", MAX_FILE_BYTES + 1),
            run.ask("big.png", "image/png", MAX_FILE_BYTES),
        )
    });
    settle(&mut vdom);
    assert_eq!(huge, None);
    assert_eq!(at_limit, Some(1), "the huge file took a ticket");
    assert!(texts().contains(&TOO_LARGE.to_owned()), "{:?}", texts());
    assert!(TOO_LARGE.contains("too large"));
}

/// `main`'s decode failing is a toast of `rejectToastLabel`, and the upload
/// area stays: the Tool is never run on a file that did not decode.
#[test]
fn a_file_that_cannot_be_decoded_is_a_toast_and_the_tool_never_runs() {
    let (mut vdom, mut run) = mount();
    let ticket = vdom.in_scope(ScopeId::APP, || run.ask("a.png", "image/png", 10));
    vdom.in_scope(ScopeId::APP, || run.arrived(ticket.unwrap(), None));
    settle(&mut vdom);
    assert!(
        texts().contains(&"Not an image".to_owned()),
        "{:?}",
        texts()
    );
    vdom.in_scope(ScopeId::APP, || assert!(run.source().is_none()));
    assert_eq!(runs(), Vec::new());
}

/// A file that was asked for, and a newer one after it, is dropped when it
/// arrives, and the dialog closing makes it stale too.
#[test]
fn a_file_read_after_a_newer_one_or_the_close_is_dropped() {
    let (vdom, mut run) = mount();
    let (first, second) = vdom.in_scope(ScopeId::APP, || {
        (
            run.ask("a.png", "image/png", 10).unwrap(),
            run.ask("b.png", "image/png", 10).unwrap(),
        )
    });
    vdom.in_scope(ScopeId::APP, || {
        run.arrived(first, Some(png("a.png")));
        assert!(run.source().is_none(), "a stale file was shown");
        run.arrived(second, Some(png("b.png")));
        assert_eq!(run.source().unwrap().name(), "b.png");
        let third = run.ask("c.png", "image/png", 10).unwrap();
        run.reset();
        run.arrived(third, Some(png("c.png")));
        assert!(run.source().is_none(), "a file arrived after the close");
    });
    assert_eq!(runs(), [("b.png".to_owned(), "red")]);
}

#[test]
fn a_result_of_more_files_than_the_limit_is_refused_whole() {
    let (mut vdom, mut run) = mount();
    vdom.in_scope(ScopeId::APP, || run.show(png("a.png")));
    answer(0, Ok(assets(MAX_ASSETS)));
    settle(&mut vdom);
    assert_eq!(shown(&vdom, &run), (Some(MAX_ASSETS), None, false));
    vdom.in_scope(ScopeId::APP, || run.edit(Box::new(|tint| tint.0 = "blue")));
    answer(1, Ok(assets(MAX_ASSETS + 1)));
    settle(&mut vdom);
    assert_eq!(
        shown(&vdom, &run),
        (None, Some(DEFAULT_ERROR.to_owned()), false)
    );
}

#[test]
fn a_result_of_more_texts_than_the_limit_is_refused() {
    let texts = |count: usize| AssetsOutput {
        groups: Vec::new(),
        texts: (0..count)
            .map(|_| AssetText::new(TextBlock::new("Tags", String::new())))
            .collect(),
    };
    assert_eq!(within(&texts(MAX_TEXTS)), Ok(()));
    assert_eq!(within(&texts(MAX_TEXTS + 1)), Err(DEFAULT_ERROR.to_owned()));
}

/// Files and text count together, and the sum cannot wrap.
#[test]
fn a_result_of_more_bytes_than_the_limit_is_refused() {
    let output = |files: usize, text: usize| AssetsOutput {
        groups: vec![AssetGroup {
            label: "Icons",
            assets: vec![icon("a.png", files)],
        }],
        texts: vec![AssetText::new(TextBlock::new("Tags", "x".repeat(text)))],
    };
    assert_eq!(within(&output(MAX_BYTES - 1, 1)), Ok(()));
    assert_eq!(within(&output(MAX_BYTES, 1)), Err(DEFAULT_ERROR.to_owned()));
    assert_eq!(
        within(&output(MAX_BYTES + 1, 0)),
        Err(DEFAULT_ERROR.to_owned())
    );
}

/// A result of nothing is a result: `main` shows an empty output, not an error.
#[test]
fn a_result_of_nothing_is_accepted() {
    assert_eq!(within(&AssetsOutput::default()), Ok(()));
}
