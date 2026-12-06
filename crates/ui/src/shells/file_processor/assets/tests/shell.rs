//! The shell as a person meets it: the upload area, then the controls, the
//! status slot and the two panes.

use super::super::made::Made;
use super::super::run::Shown;
use super::super::view::assets_area;
use super::super::{AssetsShell, ShellProps};
use super::*;
use crate::shells::file_processor::file::context::provide_controls;
use crate::shells::file_processor::tests::page::{Page, page};

fn opened() -> Element {
    let register_reset = use_callback(|_: Option<EventHandler<()>>| {});
    use_context_provider(|| ToolPresentation::Page { register_reset });
    rsx! {
        AssetsShell::<Tint> { tool: tool() }
    }
}

#[test]
fn it_opens_on_the_upload_area_with_no_controls_and_runs_nothing() {
    let page = page(|()| opened(), ());
    let slots = page.attribute("data-slot");
    assert!(slots.contains(&"upload-area".to_owned()), "{slots:?}");
    assert!(!slots.contains(&"tool-input".to_owned()), "{slots:?}");
    assert!(!slots.contains(&"tool-output".to_owned()), "{slots:?}");
    assert!(!page.has_text("Tint: red"), "controls before a file");
    assert_eq!(runs(), Vec::new());
}

/// What the work area draws for a Tool that has made `output`, or is `pending`
/// at `progress`, or has failed with `error`.
#[derive(Clone)]
struct Case {
    output: Option<AssetsOutput>,
    pending: bool,
    progress: Option<(usize, usize)>,
    slow: bool,
}

fn working(case: Case) -> Page {
    page(
        |case: Case| {
            let tool = if case.slow { slow_tool() } else { tool() };
            // The Tool's pane reads its controls from the shell's pipeline.
            provide_controls(use_signal(|| Tint("red")), |_| {});
            let shown = Shown {
                made: case.output.map(|output| Rc::new(Made::new(output))),
                error: None,
                pending: case.pending,
                progress: case.progress,
            };
            rsx! {
                {
                    assets_area(
                        &tool,
                        &Rc::new(png("a.png")),
                        &shown,
                        Callback::new(|_| {}),
                        Callback::new(|()| {}),
                    )
                }
            }
        },
        case,
    )
}

fn case(output: Option<AssetsOutput>) -> Case {
    Case {
        output,
        pending: false,
        progress: None,
        slow: false,
    }
}

#[test]
fn the_image_and_the_files_are_drawn_in_the_two_panes() {
    let page = working(case(Some(made())));
    assert_eq!(page.attribute("data-slot"), ["tool-input", "tool-output"]);
    assert!(page.has_text("Source: a.png"), "{:?}", page.texts);
    assert_eq!(page.attribute("name"), ["image-replace"]);
    assert!(page.has_text("Choose another image"), "{:?}", page.texts);
}

/// One group is a section under its label, with a card for each file: its
/// caption and further lines, and a button that downloads it.
#[test]
fn one_group_is_a_grid_of_cards_under_its_label() {
    let page = working(case(Some(made())));
    let labels = page.attribute("aria-label");
    assert_eq!(labels[..3], ["Icons", "Download a.png", "Download b.png"]);
    assert_eq!(
        page.attribute("title"),
        ["Download a.png", "Download b.png"]
    );
    assert!(page.has_text("Icons"));
    assert_eq!(page.texts.iter().filter(|text| *text == "16x16").count(), 2);
    assert!(page.has_text("maskable"), "{:?}", page.texts);
    assert!(!page.attribute("role").contains(&"tab".to_owned()));
}

/// The text is a block with Copy in its label, and the output says it has a value.
#[test]
fn each_text_is_a_block_with_copy_in_its_label() {
    let page = working(case(Some(made())));
    for text in ["Link tags", "<link />", "Manifest", "{}"] {
        assert!(page.has_text(text), "{text}: {:?}", page.texts);
    }
    assert!(
        page.attribute("aria-label")
            .iter()
            .any(|label| label.starts_with("Copy Link tags"))
    );
    assert_eq!(
        page.attribute("data-has-value").len(),
        3,
        "the output and two blocks"
    );
}

#[test]
fn several_groups_are_tabs_and_a_group_with_no_file_is_not_one() {
    let two = |second: Vec<Asset>| AssetsOutput {
        groups: vec![
            AssetGroup {
                label: "Phones",
                assets: vec![icon("p.png", 1)],
            },
            AssetGroup {
                label: "Tablets",
                assets: second,
            },
            AssetGroup {
                label: "Empty",
                assets: Vec::new(),
            },
        ],
        texts: Vec::new(),
    };
    let tabs = working(case(Some(two(vec![icon("t.png", 1)]))));
    assert_eq!(
        tabs.attribute("role")
            .iter()
            .filter(|role| *role == "tab")
            .count(),
        2
    );
    assert!(tabs.has_text("Phones") && tabs.has_text("Tablets"));
    assert!(!tabs.has_text("Empty"));
    let plain = working(case(Some(two(Vec::new()))));
    assert!(!plain.attribute("role").contains(&"tab".to_owned()));
    assert!(plain.has_text("Phones") && !plain.has_text("Tablets"));
}

/// `main`'s `outputFooter`: Download ZIP for files that no run is waiting to
/// replace, and a result of nothing still has a ZIP, as in `main`.
#[test]
fn download_zip_is_there_for_settled_files_only() {
    assert!(working(case(Some(made()))).has_text("Download ZIP"));
    assert!(working(case(Some(AssetsOutput::default()))).has_text("Download ZIP"));
    let pending = Case {
        pending: true,
        ..case(Some(made()))
    };
    assert!(!working(pending).has_text("Download ZIP"), "pending");
    assert!(!working(case(None)).has_text("Download ZIP"), "no files");
}

/// With no files the output is the placeholder, and while the first run is
/// awaited the pending label, with how far it has got. What is on show is kept
/// while the next is awaited.
#[test]
fn the_output_is_the_placeholder_or_the_pending_label_until_there_are_files() {
    let empty = working(case(None));
    assert!(
        empty.has_text("Add an image to make its icons"),
        "{:?}",
        empty.texts
    );
    assert_eq!(
        empty.attribute("data-slot").len(),
        3,
        "the placeholder is a slot"
    );
    let first = working(Case {
        pending: true,
        ..case(None)
    });
    assert!(first.has_text("Generating"), "{:?}", first.texts);
    let kept = working(Case {
        pending: true,
        ..case(Some(made()))
    });
    assert!(kept.has_text("Icons") && !kept.has_text("Generating"));
}

/// A Tool that runs on its own has no button and no key, and one with a Process
/// button has its label, or the pending label with progress while it runs.
#[test]
fn the_process_button_says_what_it_does_and_how_far_it_has_got() {
    assert!(!working(case(None)).has_text("Generate"));
    let slow = |pending, progress| Case {
        pending,
        progress,
        slow: true,
        ..case(None)
    };
    let idle = working(slow(false, None));
    assert!(idle.has_text("Generate"), "{:?}", idle.texts);
    assert!(idle.has_text("Ctrl+↵"), "the key hint: {:?}", idle.texts);
    let running = working(slow(true, Some((3, 10))));
    assert!(running.has_text("Generating 3/10"), "{:?}", running.texts);
    assert!(!running.has_text("Generate"));
    let started = working(slow(true, None));
    assert!(started.has_text("Generating"), "{:?}", started.texts);
}

/// The Tool's pane reads its controls as the shell holds them, and a Tool with
/// no controls draws no row.
#[test]
fn the_controls_row_and_the_status_slot_are_above_the_panes() {
    let (mut vdom, mut run) = mount();
    vdom.in_scope(ScopeId::APP, || run.show(png("a.png")));
    settle(&mut vdom);
    assert!(texts().contains(&"Tint: red".to_owned()), "{:?}", texts());
    assert!(texts().contains(&"Preview: red".to_owned()));
    vdom.in_scope(ScopeId::APP, || run.edit(Box::new(|tint| tint.0 = "blue")));
    settle(&mut vdom);
    assert!(texts().contains(&"Tint: blue".to_owned()));
    assert!(
        texts().contains(&"Preview: blue".to_owned()),
        "{:?}",
        texts()
    );
    answer(1, Err("Bad".to_owned()));
    settle(&mut vdom);
    assert!(texts().contains(&"Bad".to_owned()), "{:?}", texts());
}

#[test]
fn a_tool_with_no_controls_draws_no_row() {
    let (mut vdom, mut run) = mount_with(AssetsProps {
        controls: None,
        ..tool()
    });
    vdom.in_scope(ScopeId::APP, || run.show(png("a.png")));
    settle(&mut vdom);
    assert!(!texts().contains(&"Tint: red".to_owned()));
}

#[test]
fn props_of_two_tools_differ() {
    let mut other = tool();
    assert!(tool() == other.clone());
    other.placeholder = "Something else";
    assert!(tool() != other);
    other = tool();
    other.process = |_, _, _| unreachable!();
    assert!(ShellProps { tool: tool() } != ShellProps { tool: other });
    other = tool();
    other.controls = None;
    assert!(tool() != other);
    other = tool();
    other.action_label = Some("Go");
    assert!(tool() != other);
    other = tool();
    other.validate = None;
    assert!(tool() != other);
    other = tool();
    other.initial = Tint("blue");
    assert!(tool() != other);
    other = tool();
    other.zip = |_, _| Ok(Vec::new());
    assert!(tool() != other);
}

/// Two groups of one label are two tabs, each one reachable.
#[test]
fn groups_of_one_label_are_each_a_tab_of_their_own() {
    let group = |name| AssetGroup {
        label: "Icons",
        assets: vec![icon(name, 1)],
    };
    let page = working(case(Some(AssetsOutput {
        groups: vec![group("a.png"), group("b.png")],
        texts: Vec::new(),
    })));
    assert_eq!(
        page.attribute("role")
            .iter()
            .filter(|role| *role == "tab")
            .count(),
        2
    );
    let tab_ids = page.attribute("aria-controls");
    assert_eq!(tab_ids.len(), 2);
    assert_ne!(tab_ids[0], tab_ids[1]);
}
