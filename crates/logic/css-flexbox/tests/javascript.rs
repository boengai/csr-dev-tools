//! The differential test: the playground's CSS, texts and selection against
//! what `main`'s `src/utils/flexbox.ts` and `FlexboxPlayground.tsx` answered in
//! Node, over `javascript/corpus.json`. `javascript/corpus.mjs` writes the
//! corpus. Each case is a list of what a visitor did, from the four selects and
//! every pair of them to gaps and item numbers typed as text (empty, signs,
//! exponents, `0x`, fractions, NaN and infinities), and the buttons that add,
//! remove and select items. A number is text in the corpus, as `String` writes
//! it, since JSON has no NaN or Infinity.

use logic_css_flexbox::{Align, Direction, Field, Flexbox, Justify, Wrap};
use serde::Deserialize;
use serde_json::Value;

#[derive(Deserialize)]
struct Case {
    css: String,
    #[serde(rename = "gapCss")]
    gap_css: String,
    #[serde(rename = "gapText")]
    gap_text: String,
    items: Vec<[String; 3]>,
    ops: Vec<Vec<Value>>,
    selected: Option<usize>,
}

#[derive(Deserialize)]
struct Corpus {
    cases: Vec<Case>,
}

const CORPUS: &str = include_str!("javascript/corpus.json");

/// What a visitor did, replayed on the state: helpers for the one test, which
/// may `unwrap` a corpus that is ours.
#[cfg(test)]
mod replay {
    use super::*;

    fn text(op: &[Value], at: usize) -> &str {
        op[at].as_str().unwrap()
    }

    fn index(op: &[Value]) -> usize {
        usize::try_from(op[1].as_u64().unwrap()).unwrap()
    }

    /// What a visitor did, done to the state.
    pub(super) fn apply(flexbox: &mut Flexbox, op: &[Value]) {
        match text(op, 0) {
            "direction" => flexbox.direction = Direction::from_value(text(op, 1)).unwrap(),
            "justify" => flexbox.justify_content = Justify::from_value(text(op, 1)).unwrap(),
            "align" => flexbox.align_items = Align::from_value(text(op, 1)).unwrap(),
            "wrap" => flexbox.wrap = Wrap::from_value(text(op, 1)).unwrap(),
            "gap" => flexbox.set_gap(text(op, 1)),
            "add" => flexbox.add_item(),
            "remove" => flexbox.remove_item(),
            "toggle" => flexbox.toggle(index(op)),
            "item" => {
                let field = match text(op, 2) {
                    "flexGrow" => Field::Grow,
                    "flexShrink" => Field::Shrink,
                    other => {
                        assert_eq!(other, "order");
                        Field::Order
                    }
                };
                flexbox.set_item(index(op), field, text(op, 3));
            }
            other => panic!("{other}"),
        }
    }
}

use replay::apply;

#[test]
fn the_css_and_the_numbers_are_written_as_main_writes_them() {
    let corpus: Corpus = serde_json::from_str(CORPUS).unwrap();
    assert!(corpus.cases.len() > 700, "the corpus lost its cases");
    let selected = corpus.cases.iter().filter(|c| c.selected.is_some()).count();
    let grown = corpus.cases.iter().filter(|c| c.items.len() > 3).count();
    assert!(selected > 200, "{selected} cases with a selected item");
    assert!(grown > 50, "{grown} cases with an added item");
    for case in corpus.cases {
        let mut flexbox = Flexbox::default();
        for op in &case.ops {
            apply(&mut flexbox, op);
        }
        assert_eq!(flexbox.css(), case.css, "{:?}", case.ops);
        assert_eq!(flexbox.gap_text(), case.gap_text, "{:?}", case.ops);
        assert_eq!(flexbox.gap_css(), case.gap_css, "{:?}", case.ops);
        assert_eq!(
            flexbox.selected().map(|(index, _)| index),
            case.selected,
            "{:?}",
            case.ops
        );
        let items: Vec<[String; 3]> = flexbox
            .items()
            .iter()
            .map(|item| Field::ALL.map(|field| item.text(field)))
            .collect();
        assert_eq!(items, case.items, "{:?}", case.ops);
    }
}
