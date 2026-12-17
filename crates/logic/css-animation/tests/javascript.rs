//! The differential test: the CSS, the preview's declarations and the state
//! against what `main`'s `src/utils/css-animation.ts` and
//! `CssAnimationBuilder.tsx` answered in Node, over `javascript/corpus.json`.
//! `javascript/corpus.mjs` writes the corpus. Each case is a list of what a
//! visitor did: every timing, direction and fill, every text typed into the
//! duration, the iteration count and each slider (empty, signs, exponents,
//! `0x`, fractions, NaN, infinities, text that looks like CSS), the colours,
//! the buttons that add and remove keyframes, and random sequences of them.
//! A number is text in the corpus, as `String` writes it, since JSON has no
//! NaN or Infinity.

use logic_css_animation::{Animation, Direction, Field, Fill, Timing};
use serde::Deserialize;
use serde_json::Value;

#[derive(Deserialize)]
struct Case {
    ops: Vec<Vec<Value>>,
    css: String,
    animation: String,
    frames: Vec<[String; 4]>,
    color: String,
    #[serde(rename = "durationText")]
    duration_text: String,
    key: u32,
    playing: bool,
    steps: Vec<[String; 7]>,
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

    fn index(op: &[Value], at: usize) -> usize {
        usize::try_from(op[at].as_u64().unwrap()).unwrap()
    }

    fn field(name: &str) -> Field {
        match name {
            "translateX" => Field::TranslateX,
            "translateY" => Field::TranslateY,
            "rotate" => Field::Rotate,
            "scale" => Field::Scale,
            other => {
                assert_eq!(other, "opacity");
                Field::Opacity
            }
        }
    }

    /// What a visitor did, done to the state.
    pub(super) fn apply(state: &mut Animation, op: &[Value]) {
        match text(op, 0) {
            "duration" => state.set_duration(text(op, 1)),
            "timing" => state.set_timing(Timing::from_value(text(op, 1)).unwrap()),
            "direction" => state.set_direction(Direction::from_value(text(op, 1)).unwrap()),
            "fill" => state.set_fill(Fill::from_value(text(op, 1)).unwrap()),
            "iterations" => state.set_iteration_count(text(op, 1)),
            "step" => state.set_step(index(op, 1), field(text(op, 2)), text(op, 3)),
            "color" => state.set_color(index(op, 1), text(op, 2)),
            "add" => state.add_step(u8::try_from(index(op, 1)).unwrap()),
            "remove" => state.remove_step(index(op, 1)),
            "pause" => state.toggle_playing(),
            "restart" => state.restart(),
            other => panic!("{other}"),
        }
    }
}

#[test]
fn the_css_the_preview_and_the_state_are_written_as_main_writes_them() {
    let corpus: Corpus = serde_json::from_str(CORPUS).unwrap();
    assert!(corpus.cases.len() > 1000, "the corpus lost its cases");
    let grown = corpus.cases.iter().filter(|c| c.steps.len() > 2).count();
    let paused = corpus.cases.iter().filter(|c| !c.playing).count();
    assert!(grown > 100, "{grown} cases with an added keyframe");
    assert!(paused > 5, "{paused} cases with a paused preview");
    for case in corpus.cases {
        let mut state = Animation::default();
        for op in &case.ops {
            replay::apply(&mut state, op);
        }
        assert_eq!(state.css(), case.css, "{:?}", case.ops);
        assert_eq!(state.preview_animation(), case.animation, "{:?}", case.ops);
        let frames: Vec<[String; 4]> = state
            .preview_frames()
            .into_iter()
            .map(|f| {
                [
                    f.percent.to_string(),
                    f.opacity,
                    f.transform,
                    f.background_color,
                ]
            })
            .collect();
        assert_eq!(frames, case.frames, "{:?}", case.ops);
        assert_eq!(state.preview_color(), case.color, "{:?}", case.ops);
        assert_eq!(state.duration_text(), case.duration_text, "{:?}", case.ops);
        assert_eq!(state.restarts(), case.key, "{:?}", case.ops);
        assert_eq!(state.is_playing(), case.playing, "{:?}", case.ops);
        let steps: Vec<[String; 7]> = state
            .steps()
            .iter()
            .map(|s| {
                [
                    s.percent.to_string(),
                    s.text(Field::TranslateX),
                    s.text(Field::TranslateY),
                    s.text(Field::Rotate),
                    s.text(Field::Scale),
                    s.text(Field::Opacity),
                    s.background_color.clone(),
                ]
            })
            .collect();
        assert_eq!(steps, case.steps, "{:?}", case.ops);
    }
}
