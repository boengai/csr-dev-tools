//! What the shell draws, `docs/ux/file-processor.md` and `main`'s contract.

use super::super::state::Step;
use super::*;

/// The upload area fills the work area, with nothing to process yet.
#[test]
fn it_opens_on_the_upload_area_that_takes_several_files() {
    let _ = mount();
    let slots = attribute("data-slot");
    assert!(slots.contains(&"upload-area".to_owned()), "{slots:?}");
    assert!(!slots.contains(&"tool-input".to_owned()), "{slots:?}");
    assert!(!slots.contains(&"tool-output".to_owned()), "{slots:?}");
    assert!(texts().contains(&"Drop images here, or".to_owned()));
    assert_eq!(runs(), Vec::new());
}

/// The queue: the count, a row for each file with its Preview and Remove, and
/// Process under them with the count in its label.
#[test]
fn files_added_are_a_queue_with_a_preview_and_a_process_button() {
    let (mut vdom, run) = mount();
    add(&mut vdom, run, vec![png("a.png"), png("b.png")]);
    let texts = texts();
    for expected in [
        "2 images",
        "a.png",
        "b.png",
        "Quality (80)",
        "Add more images",
        "Squeeze 2 images",
        "Original",
        "Squeezed · updating…",
    ] {
        assert!(
            texts.contains(&expected.to_owned()),
            "{expected}: {texts:?}"
        );
    }
}

#[test]
fn one_file_is_processed_by_a_button_that_does_not_count() {
    let (mut vdom, run) = mount();
    add(&mut vdom, run, vec![png("a.png")]);
    let texts = texts();
    assert!(texts.contains(&"1 image".to_owned()), "{texts:?}");
    assert!(texts.contains(&"Squeeze".to_owned()), "{texts:?}");
}

#[test]
fn a_preview_that_fails_is_said_in_the_status_slot() {
    let (mut vdom, run) = mount();
    add(&mut vdom, run, vec![png("a.png")]);
    answer(0, Err("Nope".to_owned()));
    settle(&mut vdom);
    let texts = texts();
    assert!(
        texts.contains(&"Preview failed: Nope".to_owned()),
        "{texts:?}"
    );
}

#[test]
fn controls_that_are_not_complete_say_how_to_get_a_preview() {
    let (mut vdom, run) = mount();
    add(&mut vdom, run, vec![png("a.png")]);
    vdom.in_scope(ScopeId::APP, || run.edit(Box::new(|quality| quality.0 = 0)));
    settle(&mut vdom);
    let texts = texts();
    assert!(
        texts.contains(&"Choose the options above to see a preview.".to_owned()),
        "{texts:?}"
    );
}

#[test]
fn a_run_shows_how_far_it_has_got() {
    let (mut vdom, run) = mount();
    add(&mut vdom, run, vec![png("a.png"), png("b.png")]);
    vdom.in_scope(ScopeId::APP, || run.process_all());
    settle(&mut vdom);
    answer(1, Ok(webp(3)));
    settle(&mut vdom);
    let texts = texts();
    for expected in ["0 of 2", "1 of 2"] {
        assert!(
            texts.contains(&expected.to_owned()),
            "{expected}: {texts:?}"
        );
    }
    vdom.in_scope(ScopeId::APP, || assert_eq!(run.step(), Step::Processing));
}

#[test]
fn results_say_how_many_are_ready_and_offer_a_zip() {
    let (mut vdom, run) = mount();
    add(
        &mut vdom,
        run,
        vec![png("a.png"), png("b.png"), png("c.png")],
    );
    vdom.in_scope(ScopeId::APP, || run.process_all());
    settle(&mut vdom);
    answer(1, Ok(webp(3)));
    settle(&mut vdom);
    answer(2, Err("Broken".to_owned()));
    settle(&mut vdom);
    answer(3, Ok(webp(5)));
    settle(&mut vdom);
    let texts = texts();
    for expected in [
        "2 of 3 images ready",
        "Failed: Broken",
        "Download ZIP",
        "Change settings",
        "8 × 4 · 100 B → 3 B",
        "1 image could not be processed and is left out of the download.",
    ] {
        assert!(
            texts.contains(&expected.to_owned()),
            "{expected}: {texts:?}"
        );
    }
    assert!(!texts.contains(&"Download".to_owned()), "{texts:?}");
}

#[test]
fn one_result_is_downloaded_by_itself() {
    let (mut vdom, run) = mount();
    add(&mut vdom, run, vec![png("a.png"), png("b.png")]);
    vdom.in_scope(ScopeId::APP, || run.process_all());
    settle(&mut vdom);
    answer(1, Ok(webp(3)));
    settle(&mut vdom);
    answer(2, Err("Broken".to_owned()));
    settle(&mut vdom);
    let texts = texts();
    assert!(texts.contains(&"Download".to_owned()), "{texts:?}");
    assert!(!texts.contains(&"Download ZIP".to_owned()), "{texts:?}");
}

#[test]
fn closing_returns_to_the_upload_area() {
    let (mut vdom, run) = mount();
    add(&mut vdom, run, vec![png("a.png")]);
    vdom.in_scope(ScopeId::APP, || run.reset());
    settle(&mut vdom);
    let texts = texts();
    assert!(
        texts.contains(&"Drop images here, or".to_owned()),
        "{texts:?}"
    );
}

#[test]
fn removing_the_last_file_returns_to_the_upload_area() {
    let (mut vdom, run) = mount();
    add(&mut vdom, run, vec![png("a.png")]);
    vdom.in_scope(ScopeId::APP, || run.remove(0));
    settle(&mut vdom);
    let texts = texts();
    assert!(
        texts.contains(&"Drop images here, or".to_owned()),
        "{texts:?}"
    );
}

#[test]
fn props_of_two_tools_differ() {
    let mut other = tool();
    assert!(tool() == other.clone());
    other.result_label = "Else";
    assert!(tool() != other);
    other = tool();
    other.process = |_, _| Box::pin(async { Err(String::new()) });
    assert!(tool() != other);
    other = tool();
    other.zip_prefix = "other";
    assert!(tool() != other);
}

/// The shell as a person first meets it, in its dialog frame.
#[test]
fn the_shell_opens_on_the_upload_area_with_no_input_pane() {
    use crate::frame::presentation::ToolPresentation;
    use crate::shells::file_processor::tests::page::{Page, page};

    fn shell() -> Element {
        let register_reset = use_callback(|_: Option<EventHandler<()>>| {});
        use_context_provider(|| ToolPresentation::Page { register_reset });
        rsx! {
            super::super::BatchShell::<Quality> { tool: tool() }
        }
    }
    let slots: Page = page(|()| shell(), ());
    let slots = slots.attribute("data-slot");
    assert!(slots.contains(&"upload-area".to_owned()), "{slots:?}");
    assert!(!slots.contains(&"tool-input".to_owned()), "{slots:?}");
    assert!(!slots.contains(&"tool-output".to_owned()), "{slots:?}");
}
