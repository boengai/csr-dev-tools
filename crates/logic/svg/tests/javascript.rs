//! The differential test: logic-svg against what `main`'s own `optimizeSvg`
//! (`src/utils/svg-optimize.ts`) answered in Node, over `javascript/corpus.json`.
//! `javascript/corpus.mjs` writes the corpus: the cases of the React spec and
//! the journeys, edge cases for each of the nine replacements, and sources built
//! at random from the pieces that make them differ.

use logic_svg::optimize;
use serde::Deserialize;

#[derive(Deserialize)]
struct Case {
    input: String,
    optimized: String,
    #[serde(rename = "optimizedSize")]
    optimized_size: usize,
    #[serde(rename = "originalSize")]
    original_size: usize,
    savings: String,
}

#[test]
fn every_source_is_optimized_as_main_optimizes_it() {
    let cases: Vec<Case> = serde_json::from_str(include_str!("javascript/corpus.json")).unwrap();
    assert!(cases.len() > 1500, "{} cases", cases.len());
    for case in cases {
        let made = optimize(&case.input);
        assert_eq!(made.optimized, case.optimized, "{:?}", case.input);
        assert_eq!(made.optimized_size, case.optimized_size, "{:?}", case.input);
        assert_eq!(made.original_size, case.original_size, "{:?}", case.input);
        assert_eq!(made.savings, case.savings, "{:?}", case.input);
    }
}
