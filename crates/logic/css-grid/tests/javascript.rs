//! The differential test: the playground's CSS and labels against what `main`'s
//! `src/utils/css-grid.ts` and `GridPlayground.tsx` answered in Node, over
//! `javascript/corpus.json`. `javascript/corpus.mjs` writes the corpus. It covers
//! every pair of alignments, templates made of the words a template has and of
//! the six characters the sanitizer cuts, and gaps and counts typed as text:
//! empty, signs, exponents, `0x`, fractions, NaN and infinities. A number is
//! text in the corpus, as `String` writes it, since JSON has no NaN or Infinity.

use logic_css_grid::{Align, Grid, MAX_ITEMS};
use serde::Deserialize;

#[derive(Deserialize)]
struct Container {
    #[serde(rename = "alignItems")]
    align_items: String,
    columns: String,
    gap: String,
    #[serde(rename = "justifyItems")]
    justify_items: String,
    rows: String,
    value: String,
}

#[derive(Deserialize)]
struct Typed {
    #[serde(rename = "gapLabel")]
    gap_label: String,
    input: String,
    #[serde(rename = "itemsLabel")]
    items_label: String,
    length: Option<usize>,
    text: String,
}

#[derive(Deserialize)]
struct Corpus {
    boxes: Vec<Typed>,
    containers: Vec<Container>,
}

const CORPUS: &str = include_str!("javascript/corpus.json");

#[test]
fn the_css_is_written_as_main_writes_it() {
    let corpus: Corpus = serde_json::from_str(CORPUS).unwrap();
    assert!(corpus.containers.len() > 900, "the corpus lost its inputs");
    let cut = corpus
        .containers
        .iter()
        .filter(|case| case.columns.contains([';', '{', '}', '\\', '<', '>']))
        .count();
    assert!(cut > 50, "{cut} templates with a character to cut");
    for case in corpus.containers {
        let mut grid = Grid::new(
            &case.columns,
            &case.rows,
            Align::from_value(&case.justify_items).unwrap(),
            Align::from_value(&case.align_items).unwrap(),
        );
        grid.set_gap(&case.gap);
        assert_eq!(
            grid.css(),
            case.value,
            "{:?} {:?} {:?}",
            case.columns,
            case.rows,
            case.gap
        );
    }
}

#[test]
fn a_box_takes_text_as_main_takes_it() {
    let corpus: Corpus = serde_json::from_str(CORPUS).unwrap();
    assert!(corpus.boxes.len() > 400, "the corpus lost its inputs");
    let counted = corpus.boxes.iter().filter(|b| b.length.is_some()).count();
    assert!(counted > 400, "{counted} counts to compare");
    for case in corpus.boxes {
        let mut grid = Grid::default();
        grid.set_gap(&case.input);
        grid.set_items(&case.input);
        assert_eq!(grid.gap_text(), case.text, "{:?}", case.input);
        assert_eq!(grid.items_text(), case.text, "{:?}", case.input);
        assert_eq!(grid.gap_label(), case.gap_label, "{:?}", case.input);
        assert_eq!(grid.items_label(), case.items_label, "{:?}", case.input);
        match case.length {
            Some(length) => assert_eq!(
                grid.item_count(),
                length.min(usize::from(MAX_ITEMS)),
                "{:?}",
                case.input
            ),
            // Past what the corpus asks of an array: the port stops at its most.
            None => assert_eq!(
                grid.item_count(),
                usize::from(MAX_ITEMS),
                "{:?}",
                case.input
            ),
        }
    }
}
