//! The shell as a person meets it: the upload area, then the controls, the
//! status slot and the two panes.

use super::super::run::{Made, Shown};
use super::super::view::{controls_row, file_area};
use super::super::{FileShell, ShellProps};
use super::*;
use crate::frame::presentation::ToolPresentation;
use crate::shells::file_processor::tests::page::{Page, page};

fn opened() -> Element {
    let register_reset = use_callback(|_: Option<EventHandler<()>>| {});
    use_context_provider(|| ToolPresentation::Page { register_reset });
    rsx! {
        FileShell::<Quality> { tool: tool() }
    }
}

#[test]
fn it_opens_on_the_upload_area_with_no_controls_and_runs_nothing() {
    let page = page(|()| opened(), ());
    let slots = page.attribute("data-slot");
    assert!(slots.contains(&"upload-area".to_owned()), "{slots:?}");
    assert!(!slots.contains(&"tool-input".to_owned()), "{slots:?}");
    assert!(!page.has_text("Quality (80)"), "controls before a file");
    assert_eq!(runs(), Vec::new());
}

/// What the work area draws for a run that has `made` a file, or is `pending`,
/// or has failed with `error`.
fn working(made: Option<usize>, error: Option<&str>, pending: bool) -> Page {
    page(
        |(made, error, pending): (Option<usize>, Option<String>, bool)| {
            let tool = tool();
            let run = use_file_run(&tool, None);
            let shown = Shown {
                made: made.map(|len| Rc::new(Made::new(jpeg(len)))),
                error,
                pending,
            };
            rsx! {
                {controls_row(&tool, &run)}
                {file_area(&tool, &run, &Rc::new(png("a.png")), &shown, Callback::new(|_| {}))}
            }
        },
        (made, error.map(str::to_owned), pending),
    )
}

#[test]
fn the_controls_the_image_and_the_result_are_drawn_in_the_two_panes() {
    let page = working(Some(40), None, false);
    assert_eq!(page.attribute("data-slot"), ["tool-input", "tool-output"]);
    assert!(page.has_text("Quality (80)"), "{:?}", page.texts);
    assert!(page.has_text("Source: a.png"), "{:?}", page.texts);
    assert!(
        page.has_text("Result: 40 bytes, settled"),
        "{:?}",
        page.texts
    );
    assert_eq!(page.attribute("name"), ["image-replace"]);
}

/// `main`'s `outputFooter`: Download only for a file no run is waiting to
/// replace.
#[test]
fn download_is_there_for_a_settled_file_only() {
    assert!(working(Some(40), None, false).has_text("Download"));
    assert!(
        !working(Some(40), None, true).has_text("Download"),
        "pending"
    );
    assert!(
        !working(None, Some("bad"), false).has_text("Download"),
        "failed"
    );
    assert!(!working(None, None, true).has_text("Download"), "first run");
}

#[test]
fn the_result_pane_is_told_whether_a_run_is_pending() {
    assert!(working(Some(40), None, true).has_text("Result: 40 bytes, pending"));
    assert!(working(Some(40), None, false).has_text("Result: 40 bytes, settled"));
}

#[test]
fn props_of_two_tools_differ() {
    let mut other = tool();
    assert!(tool() == other.clone());
    other.initial = Quality(10);
    assert!(tool() != other);
    other = tool();
    other.process = |_, _| unreachable!();
    assert!(
        ShellProps {
            tool: tool(),
            limit: None
        } != ShellProps {
            tool: other,
            limit: None
        }
    );
    other = tool();
    assert!(
        ShellProps {
            tool: tool(),
            limit: None
        } != ShellProps {
            tool: tool(),
            limit: Some(1)
        }
    );
    other.error_label = Some("Failed");
    assert!(tool() != other);
}
