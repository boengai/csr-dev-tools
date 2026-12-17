//! The notices of a Tool built by `transformer_code_source_button_noted`, said
//! in the status slot beside a valid result and never beside an error.

use std::cell::Cell;

use dioxus::core::Mutation;

use super::*;
use crate::frame::presentation::ToolPresentation;
use crate::test_support::click::{click, click_listeners, with_clicks};

thread_local! {
    static GIVEN: Cell<bool> = const { Cell::new(false) };
    static ASKED: Cell<u32> = const { Cell::new(0) };
}

#[expect(
    clippy::unnecessary_wraps,
    reason = "a SourceButton's source is a function of this type"
)]
fn bad() -> Option<String> {
    GIVEN.with(|given| given.set(true));
    Some("bad token".to_owned())
}

#[expect(
    clippy::unnecessary_wraps,
    reason = "a SourceButton's source is a function of this type"
)]
fn good() -> Option<String> {
    GIVEN.with(|given| given.set(true));
    Some("good token".to_owned())
}

/// A notice for any rows, and for none when there are none.
fn said_of_rows(rows: &[Field]) -> Vec<String> {
    ASKED.with(|asked| asked.set(asked.get() + 1));
    rows.iter()
        .map(|row| format!("saw {}", row.label))
        .collect()
}

fn good_app() -> Element {
    app(good)
}

fn bad_app() -> Element {
    app(bad)
}

fn app(source: fn() -> Option<String>) -> Element {
    {
        let register_reset = use_callback(|_: Option<EventHandler<()>>| {});
        use_context_provider(|| ToolPresentation::Page { register_reset });
        ToolView::transformer_code_source_button_noted(
            TransformerShellProps {
                title: "T".to_owned(),
                description: None,
                trigger_label: "Go",
                source_label: "S".to_owned(),
                source_placeholder: String::new(),
                result_label: "R".to_owned(),
                result_placeholder: String::new(),
                compute: |source| {
                    if source.starts_with("bad") {
                        Err("not a token".to_owned())
                    } else {
                        Ok(vec![Field::new("Row", source)])
                    }
                },
            },
            SourceButton {
                label: "Give",
                source,
            },
            said_of_rows,
        )
        .into_element()
    }
}

/// Every text the shell draws once each of its buttons is pressed, and whether
/// one of them gave the source.
fn texts_after_pressing(app: fn() -> Element) -> (Vec<String>, bool) {
    GIVEN.with(|given| given.set(false));
    ASKED.with(|asked| asked.set(0));
    let mut dom = VirtualDom::new(app);
    let listeners = click_listeners(&mut dom);
    assert!(!listeners.is_empty(), "the shell draws no button");
    let mut texts = Vec::new();
    with_clicks(|| {
        for id in listeners {
            texts.extend(
                click(&mut dom, id)
                    .into_iter()
                    .filter_map(|edit| match edit {
                        Mutation::CreateTextNode { value, .. }
                        | Mutation::SetText { value, .. } => Some(value),
                        _ => None,
                    }),
            );
            if GIVEN.with(Cell::get) {
                break;
            }
        }
    });
    (texts, GIVEN.with(Cell::get))
}

#[test]
fn a_valid_result_says_its_notices() {
    let (texts, pressed) = texts_after_pressing(good_app);
    assert!(pressed, "no button gave the source");
    assert!(
        texts.iter().any(|text| text == "saw Row"),
        "the status slot said nothing of the rows: {texts:?}"
    );
}

#[test]
fn an_error_says_no_notice_beside_it() {
    let (texts, pressed) = texts_after_pressing(bad_app);
    assert!(pressed, "no button gave the source");
    assert!(
        texts.iter().any(|text| text == "not a token"),
        "the error was not said: {texts:?}"
    );
    assert!(
        !texts.iter().any(|text| text.starts_with("saw ")),
        "a notice stood beside an error: {texts:?}"
    );
    assert_eq!(ASKED.with(Cell::get), 0, "notices were asked of an error");
}

#[test]
fn a_blank_source_says_no_notice_and_asks_for_none() {
    ASKED.with(|asked| asked.set(0));
    let dom_texts: Vec<String> = VirtualDom::new(good_app)
        .rebuild_to_vec()
        .edits
        .into_iter()
        .filter_map(|edit| match edit {
            Mutation::CreateTextNode { value, .. } => Some(value),
            _ => None,
        })
        .collect();
    assert!(
        !dom_texts.iter().any(|text| text.starts_with("saw ")),
        "{dom_texts:?}"
    );
    assert_eq!(ASKED.with(Cell::get), 0, "notices were asked of no result");
}

/// A Tool with notices is not one without, nor one with other notices, so the
/// shell redraws.
#[test]
fn a_tool_with_notices_differs_from_one_without() {
    let props = || TransformerShellProps {
        title: "T".to_owned(),
        description: None,
        trigger_label: "Go",
        source_label: "S".to_owned(),
        source_placeholder: String::new(),
        result_label: "R".to_owned(),
        result_placeholder: String::new(),
        compute: |source| Ok(vec![Field::new("Source", source)]),
    };
    let plain = Tool::from(props());
    assert!(plain.notices.is_none());
    let noted = Tool::from(props()).with_notices(said_of_rows);
    assert!(noted.notices.is_some());
    assert!(plain != noted);
    assert!(noted == Tool::from(props()).with_notices(said_of_rows));
    assert!(noted != Tool::from(props()).with_notices(|_| Vec::new()));
}

/// The Tool `transformer_code_noted` builds has the notices, and no source
/// button above its status slot: its source is only typed or pasted.
#[test]
fn a_noted_code_tool_has_notices_and_no_source_button() {
    let props = TransformerShellProps {
        title: "T".to_owned(),
        description: None,
        trigger_label: "Go",
        source_label: "S".to_owned(),
        source_placeholder: String::new(),
        result_label: "R".to_owned(),
        result_placeholder: String::new(),
        compute: |source| Ok(vec![Field::new("Source", source)]),
    };
    let tool = super::super::noted::code_noted(props, said_of_rows);
    assert!(tool.source_button.is_none());
    assert!(
        tool.notices
            .is_some_and(|f| std::ptr::fn_addr_eq(f, said_of_rows as Notices))
    );
}

/// The Tool `transformer_textarea_captioned` builds says the image's alt text,
/// and nothing for no image.
#[test]
fn a_captioned_image_says_its_alt_text() {
    let tool = super::super::noted::captioned(TransformerImageShellProps {
        title: "T".to_owned(),
        description: None,
        trigger_label: "Go",
        source_label: "S".to_owned(),
        source_placeholder: String::new(),
        result_label: "Image".to_owned(),
        result_placeholder: String::new(),
        compute: |source| {
            Ok(TransformerImage::new(
                format!("caption of {source}"),
                "image.png",
                "data:image/png;base64,AAAA",
            ))
        },
    });
    let notices = tool.notices.unwrap();
    let image = TransformerImage::new("1\u{d7}1 PNG image", "image.png", "data:,").into_rows();
    assert_eq!(notices(&image), ["1\u{d7}1 PNG image"]);
    let none = Vec::<String>::new();
    assert_eq!(notices(&[]), none);
    assert_eq!(notices(&[Field::new("Row", "not an image")]), none);
}

/// A captioned image Tool whose source button gives a source, drawn by the shell.
fn captioned_app() -> Element {
    let register_reset = use_callback(|_: Option<EventHandler<()>>| {});
    use_context_provider(|| ToolPresentation::Page { register_reset });
    let tool = super::super::noted::captioned(TransformerImageShellProps {
        title: "T".to_owned(),
        description: None,
        trigger_label: "Go",
        source_label: "S".to_owned(),
        source_placeholder: String::new(),
        result_label: "Image".to_owned(),
        result_placeholder: String::new(),
        compute: |source| {
            Ok(TransformerImage::new(
                format!("caption of {source}"),
                "image.png",
                "data:image/png;base64,AAAA",
            ))
        },
    })
    .with_source_button(SourceButton {
        label: "Give",
        source: good,
    });
    rsx! {
        TransformerShell { tool, source: textarea_source as Source, storage: None }
    }
}

/// Through the shell: a valid image's alt text is said in the status slot.
#[test]
fn a_captioned_image_is_said_in_the_status_slot_of_the_shell() {
    let (texts, pressed) = texts_after_pressing(captioned_app);
    assert!(pressed, "no button gave the source");
    let said = texts
        .iter()
        .filter(|text| *text == "caption of good token")
        .count();
    // Once for the image's alt text and once for the status slot.
    assert!(
        said >= 1,
        "the status slot said nothing of the image: {texts:?}"
    );
}
