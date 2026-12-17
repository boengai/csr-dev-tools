//! The differential test: the shadow's CSS against what `main`'s
//! `src/utils/box-shadow.ts` answered in Node, over `javascript/corpus.json`.
//! `javascript/corpus.mjs` writes the corpus. It covers short and long hex,
//! text that is no colour, alpha halves, negative and huge values, and numbers
//! that JavaScript writes with an exponent. A number is text in the corpus, as
//! `String` writes it, since JSON has no NaN or Infinity.

use logic_aspect_ratio::to_number;
use logic_box_shadow::{BoxShadow, Field, hex_to_rgba};
use serde::Deserialize;

#[derive(Deserialize)]
struct Box {
    input: String,
    value: Option<String>,
}

#[derive(Deserialize)]
struct Colour {
    hex: String,
    alpha: String,
    value: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Shadow {
    alpha: String,
    blur: String,
    color: String,
    h_offset: String,
    inset: bool,
    spread: String,
    v_offset: String,
    value: String,
}

#[derive(Deserialize)]
struct Corpus {
    boxes: Vec<Box>,
    hex: Vec<Colour>,
    shadows: Vec<Shadow>,
}

const CORPUS: &str = include_str!("javascript/corpus.json");

#[test]
fn a_colour_is_written_as_main_writes_it() {
    let corpus: Corpus = serde_json::from_str(CORPUS).unwrap();
    assert!(corpus.hex.len() > 1500, "the corpus lost its inputs");
    for case in corpus.hex {
        assert_eq!(
            hex_to_rgba(&case.hex, to_number(&case.alpha)),
            case.value,
            "{:?} {}",
            case.hex,
            case.alpha
        );
    }
}

#[test]
fn a_shadow_is_written_as_main_writes_it() {
    let corpus: Corpus = serde_json::from_str(CORPUS).unwrap();
    assert!(corpus.shadows.len() > 1500, "the corpus lost its inputs");
    for case in corpus.shadows {
        let shadow = BoxShadow {
            alpha: to_number(&case.alpha),
            blur: to_number(&case.blur),
            color: case.color.clone(),
            h_offset: to_number(&case.h_offset),
            inset: case.inset,
            spread: to_number(&case.spread),
            v_offset: to_number(&case.v_offset),
        };
        assert_eq!(shadow.css(), case.value, "{:?}", case.color);
        assert_eq!(shadow.declaration(), format!("box-shadow: {};", case.value));
    }
}

#[test]
fn a_box_takes_text_as_main_takes_it() {
    let corpus: Corpus = serde_json::from_str(CORPUS).unwrap();
    assert!(corpus.boxes.len() > 400, "the corpus lost its inputs");
    let (mut taken, mut refused) = (0, 0);
    for case in corpus.boxes {
        for field in Field::ALL {
            let mut shadow = BoxShadow::default();
            shadow.set(field, &case.input);
            let want = match &case.value {
                Some(value) => value.clone(),
                None => BoxShadow::default().text(field),
            };
            assert_eq!(shadow.text(field), want, "{field:?} {:?}", case.input);
        }
        if case.value.is_some() {
            taken += 1;
        } else {
            refused += 1;
        }
    }
    assert!(
        taken > 300 && refused > 10,
        "{taken} taken, {refused} refused"
    );
}
