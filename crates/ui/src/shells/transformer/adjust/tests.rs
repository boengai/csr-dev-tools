//! What the adjust row draws, how what it holds is read, and the shell around it.

use super::super::choice::tests::{Drawn, drawn, of, row_edits};
use super::super::image::TransformerImage;
use super::super::kind::Image;
use super::super::run::use_transform;
use super::*;
use crate::shells::codec::SelectChoice;
use crate::test_support::templates::Templates;

const LEVELS: &[SelectChoice] = &[
    SelectChoice {
        value: "L",
        label: "Low (L)",
    },
    SelectChoice {
        value: "H",
        label: "High (H)",
    },
];

const CONTROLS: &[Adjust] = &[
    Adjust::Range(RowRange {
        label: "Size",
        unit: "px",
        min: 128,
        max: 512,
        initial: 256,
    }),
    Adjust::Select(RowSelect {
        label: "Level",
        options: LEVELS,
        initial: "L",
        only_while: None,
    }),
    Adjust::Color(RowColor {
        label: "Foreground",
        initial: "#000000",
    }),
    Adjust::Color(RowColor {
        label: "Background",
        initial: "#ffffff",
    }),
];

static ROW: AdjustRow = AdjustRow {
    adjustments: CONTROLS,
    result_label: "QR Code",
};

fn drawn_with(chosen: &'static str) -> Drawn {
    row_edits(&ROW, chosen, "")
}

/// The attributes that never change, which are in no edit.
fn fixed_attributes(chosen: &'static str) -> Templates {
    let mut templates = Templates::default();
    VirtualDom::new_with_props(
        |chosen: &'static str| {
            let transform = use_transform(Compute::Chosen(|_, _| Ok(String::new())), chosen, None);
            ROW.draw(transform)
        },
        chosen,
    )
    .rebuild(&mut templates);
    templates
}

#[test]
fn the_tool_opens_on_each_controls_initial_value() {
    assert_eq!(ROW.initial(), "256\u{1f}L\u{1f}#000000\u{1f}#ffffff");
}

#[test]
fn the_output_is_named_for_the_row_whatever_is_held() {
    assert_eq!(ROW.label("512\u{1f}H\u{1f}#ff0000\u{1f}#00ff00"), "QR Code");
}

#[test]
fn the_range_shows_its_value_and_unit_in_its_label() {
    let (_, texts) = drawn_with("300\u{1f}L\u{1f}#000000\u{1f}#ffffff");
    assert!(texts.iter().any(|text| text == "Size: 300px"), "{texts:?}");
}

#[test]
fn the_range_holds_its_bounds_and_its_value() {
    let (attributes, _) = drawn_with("300\u{1f}L\u{1f}#000000\u{1f}#ffffff");
    assert_eq!(of(&attributes, "min"), ["128", "128"]);
    assert_eq!(of(&attributes, "max"), ["512", "512"]);
    let fixed = fixed_attributes("300\u{1f}L\u{1f}#000000\u{1f}#ffffff");
    for kind in ["range", "number", "color"] {
        assert!(fixed.attributes.contains(&("type", kind)), "{kind}");
    }
}

#[test]
fn the_select_is_drawn_under_its_label_with_its_options() {
    let (attributes, texts) = drawn_with("256\u{1f}H\u{1f}#000000\u{1f}#ffffff");
    assert!(of(&attributes, "for").contains(&"selects-1"));
    for text in ["Level", "High (H)"] {
        assert!(texts.iter().any(|drawn| drawn == text), "{text}");
    }
}

#[test]
fn each_colour_input_sits_under_its_label_and_holds_its_colour() {
    let (attributes, texts) = drawn_with("256\u{1f}L\u{1f}#112233\u{1f}#aabbcc");
    for text in ["Foreground", "Background"] {
        assert!(texts.iter().any(|drawn| drawn == text), "{text}");
    }
    assert!(of(&attributes, "for").ends_with(&["adjust-2", "adjust-3"]));
    assert!(of(&attributes, "id").ends_with(&["adjust-2", "adjust-3"]));
    assert_eq!(
        of(&attributes, "aria-label")
            .iter()
            .filter(|label| ["Foreground", "Background"].contains(label))
            .count(),
        2
    );
    assert!(of(&attributes, "value").ends_with(&["#112233", "#aabbcc"]));
}

#[test]
fn a_select_that_is_not_shown_is_not_drawn_but_keeps_its_value() {
    const HIDDEN: &[Adjust] = &[
        Adjust::Select(RowSelect {
            label: "Mode",
            options: LEVELS,
            initial: "L",
            only_while: None,
        }),
        Adjust::Select(RowSelect {
            label: "Detail",
            options: LEVELS,
            initial: "H",
            only_while: Some((0, "H")),
        }),
    ];
    static HIDING: AdjustRow = AdjustRow {
        adjustments: HIDDEN,
        result_label: "Out",
    };
    assert_eq!(HIDING.initial(), "L\u{1f}H");
    let (_, texts) = row_edits(&HIDING, "L\u{1f}H", "");
    assert!(texts.iter().any(|text| text == "Mode"));
    assert!(!texts.iter().any(|text| text == "Detail"));
}

#[test]
fn compute_takes_the_source_and_what_the_row_holds() {
    let compute =
        Compute::ChosenImage(|source, chosen| Ok(TransformerImage::new(chosen, "a.png", source)));
    let rows = compute.run("hello", "256\u{1f}L", "").expect("rows");
    let view = ImageViewForTest::of(&rows);
    assert_eq!(view, ("256\u{1f}L".to_owned(), "hello".to_owned()));
}

#[test]
fn a_blank_source_runs_to_no_rows_and_an_error_is_the_error() {
    let blank = Compute::ChosenImage(|_, _| Ok(TransformerImage::new("a", "b", "c")));
    assert!(blank.run("  ", "x", "").expect("rows").is_empty());
    let failing = Compute::ChosenImage(|_, _| Err("too long".to_owned()));
    assert_eq!(
        failing.run("hello", "x", "").err(),
        Some("too long".to_owned())
    );
}

#[test]
fn two_computes_are_the_same_only_if_they_are_the_same_function() {
    fn one(_: &str, _: &str) -> Result<TransformerImage, String> {
        Err(String::new())
    }
    fn other(_: &str, _: &str) -> Result<TransformerImage, String> {
        Err("other".to_owned())
    }
    assert!(Compute::ChosenImage(one) == Compute::ChosenImage(one));
    assert!(Compute::ChosenImage(one) != Compute::ChosenImage(other));
    assert!(Compute::ChosenImage(one) != Compute::Chosen(|_, _| Ok(String::new())));
}

/// The image's alt and src, as the shell keeps them.
struct ImageViewForTest;

impl ImageViewForTest {
    fn of(rows: &[crate::components::field_list::Field]) -> (String, String) {
        let view = super::super::image::ImageView::of(rows).expect("an image");
        (view.alt.to_owned(), view.src.to_owned())
    }
}

fn props() -> TransformerAdjustShellProps {
    TransformerAdjustShellProps {
        title: "QR".to_owned(),
        description: None,
        trigger_label: "Open",
        source_label: "Text".to_owned(),
        source_placeholder: String::new(),
        result_label: "QR Code",
        result_placeholder: "Type something".to_owned(),
        adjustments: CONTROLS,
        compute: |source, chosen| Ok(TransformerImage::new(chosen, "qr.png", source)),
    }
}

#[test]
fn the_tool_has_the_row_the_props_name_and_an_image_output() {
    let tool = adjust_tool::<Image>(props());
    assert!(tool.compute == Compute::ChosenImage(props().compute));
    assert!(tool.controls.is_some());
    assert!(tool.source_button.is_none());
    assert_eq!(tool.result_placeholder, "Type something");
}

#[test]
fn the_shell_draws_the_row_above_the_empty_output() {
    use crate::frame::presentation::ToolPresentation;
    use crate::shells::transformer::TransformerShell;
    use crate::shells::transformer::source::{Source, text_source};

    fn app() -> Element {
        let register_reset = use_callback(|_: Option<EventHandler<()>>| {});
        use_context_provider(|| ToolPresentation::Page { register_reset });
        let tool = adjust_tool::<Image>(props());
        rsx! {
            TransformerShell { tool, source: text_source as Source, storage: None }
        }
    }
    let mut templates = Templates::default();
    let (_, texts) = drawn(VirtualDom::new(app).rebuild_to_vec().edits);
    VirtualDom::new(app).rebuild(&mut templates);
    for text in ["Size: 256px", "Foreground", "Background", "Type something"] {
        assert!(texts.iter().any(|drawn| drawn == text), "{text}: {texts:?}");
    }
    assert!(templates.attributes.contains(&("type", "color")));
}
