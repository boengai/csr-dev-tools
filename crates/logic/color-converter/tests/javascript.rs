//! The differential test: the Tool's boxes against what `main`'s Color
//! Converter did in Node, over `javascript/corpus.json`. `javascript/corpus.mjs`
//! writes the corpus from `main`'s wasm `convert_color` and its handlers. It
//! covers every format both ways, rounding ties, channels out of range, short
//! and long hex, case, whitespace of every kind and text that is no colour.

use logic_color_converter::{Converter, Format, Typed};
use serde::Deserialize;

#[derive(Deserialize)]
struct Fields {
    hex: String,
    rgb: String,
    oklch: String,
    hsl: String,
    lab: String,
    lch: String,
}

#[derive(Deserialize)]
struct Case {
    format: String,
    input: String,
    blank: bool,
    fields: Option<Fields>,
    error: Option<String>,
}

#[derive(Deserialize)]
struct Picker {
    text: String,
    value: String,
}

#[derive(Deserialize)]
struct Corpus {
    cases: Vec<Case>,
    pickers: Vec<Picker>,
}

const CORPUS: &str = include_str!("javascript/corpus.json");

fn format(key: &str) -> Option<Format> {
    Format::ALL.into_iter().find(|format| format.key() == key)
}

fn texts(converter: &Converter) -> [&str; 6] {
    [
        Format::Hex,
        Format::Rgb,
        Format::Oklch,
        Format::Hsl,
        Format::Lab,
        Format::Lch,
    ]
    .map(|format| converter.fields().get(format))
}

#[test]
fn every_text_converts_as_main_converts_it() {
    let corpus: Corpus = serde_json::from_str(CORPUS).unwrap();
    assert!(corpus.cases.len() > 7000, "the corpus lost its inputs");
    let (mut colours, mut errors) = (0, 0);
    for case in corpus.cases.iter().filter(|case| !case.blank) {
        let format = format(&case.format).unwrap();
        let mut converter = Converter::default();
        converter.settle(format, &case.input);
        let want = case.fields.as_ref().unwrap();
        let want = [
            &want.hex,
            &want.rgb,
            &want.oklch,
            &want.hsl,
            &want.lab,
            &want.lch,
        ];
        assert_eq!(texts(&converter), want, "{} {:?}", case.format, case.input);
        assert_eq!(
            converter.error(),
            case.error.as_deref(),
            "{} {:?}",
            case.format,
            case.input
        );
        if case.error.is_some() {
            errors += 1;
        } else {
            colours += 1;
        }
    }
    assert!(
        colours > 3000 && errors > 3000,
        "{colours} colours, {errors} errors"
    );
}

#[test]
fn a_box_is_blank_when_javascripts_trim_leaves_nothing() {
    let corpus: Corpus = serde_json::from_str(CORPUS).unwrap();
    for case in corpus.cases {
        let mut converter = Converter::default();
        let typed = converter.type_into(format(&case.format).unwrap(), case.input.clone());
        let want = if case.blank {
            Typed::Blank
        } else {
            Typed::Pending
        };
        assert_eq!(typed, want, "{} {:?}", case.format, case.input);
    }
}

#[test]
fn the_picker_shows_what_main_shows() {
    let corpus: Corpus = serde_json::from_str(CORPUS).unwrap();
    assert!(corpus.pickers.len() > 1000, "the corpus lost its inputs");
    for picker in corpus.pickers {
        let mut converter = Converter::default();
        converter.type_into(Format::Hex, picker.text.clone());
        assert_eq!(converter.picker_value(), picker.value, "{:?}", picker.text);
    }
}
