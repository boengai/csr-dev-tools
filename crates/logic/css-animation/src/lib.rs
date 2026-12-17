//! CSS Animation Builder's CSS, `main`'s `src/utils/css-animation.ts` and the
//! handlers and preview of `CssAnimationBuilder.tsx`: an animation's keyframes
//! (a transform, an opacity and a colour at each of five percentages), its
//! duration, timing, iteration count, direction and fill mode, the CSS to copy,
//! the declarations the preview wears, and what the controls do to them.
//! `main` builds the text with JavaScript's number-to-string and reads a box
//! with `Number`, so every number goes through `logic-aspect-ratio`.
//!
//! Nothing here grows with what is typed: there are at most five keyframes
//! (one for each of [`PERCENTS`]), and every number is written in at most 25
//! characters. The one free text, the iteration count, is held as typed, and
//! the CSS it makes is the number it reads as, or `1`.

mod animation;
mod keywords;
mod preview;
mod step;

pub use animation::Animation;
pub use keywords::{Direction, Fill, Timing};
pub use preview::{Frame, PREVIEW_NAME};
pub use step::{Field, Step};

use logic_aspect_ratio::{to_js_string, to_number};

/// The name of the animation in the CSS to copy.
pub const NAME: &str = "custom-animation";

/// The percentages a keyframe can sit at: `main`'s `AVAILABLE_PERCENTS`.
pub const PERCENTS: [u8; 5] = [0, 25, 50, 75, 100];

/// The fewest keyframes: the remove button stops at two.
pub const MIN_STEPS: usize = 2;

/// The longest iteration count the box takes, in characters. The CSS it makes
/// is a number or `1`, so no more is useful.
pub const ITERATIONS_MAX_LEN: usize = 64;

/// The lowest and highest value of the duration slider, and its step.
pub const DURATION_RANGE: (f64, f64) = (0.1, 10.0);

/// The step of the duration slider.
pub const DURATION_STEP: f64 = 0.1;

/// `main`'s `AnimationConfig`.
#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    pub direction: Direction,
    pub duration: f64,
    pub fill: Fill,
    /// What the box holds, as typed: the CSS reads it with [`iterations`].
    pub iteration_count: String,
    pub steps: Vec<Step>,
    pub timing: Timing,
}

impl Default for Config {
    /// `DEFAULT_ANIMATION_CONFIG`: a fade-in over a second.
    fn default() -> Self {
        let mut from = Step::new(0);
        from.opacity = 0.0;
        Self {
            direction: Direction::default(),
            duration: 1.0,
            fill: Fill::default(),
            iteration_count: "1".to_owned(),
            steps: vec![from, Step::new(100)],
            timing: Timing::default(),
        }
    }
}

/// `sanitizeIterationCount`: `infinite`, or the number the text reads as when
/// that is finite and above zero, or `1`.
pub fn iterations(text: &str) -> String {
    if text == "infinite" {
        return "infinite".to_owned();
    }
    let number = to_number(text);
    if number.is_finite() && number > 0.0 {
        to_js_string(number)
    } else {
        "1".to_owned()
    }
}

/// The steps by percent, the way `generateAnimationCss` sorts them (a sort that
/// keeps equal percentages in the order given).
fn sorted(steps: &[Step]) -> Vec<&Step> {
    let mut sorted: Vec<&Step> = steps.iter().collect();
    sorted.sort_by_key(|step| step.percent);
    sorted
}

/// `generateAnimationCss`: the `@keyframes` rule, then the rule for
/// `.animated-element` that wears it.
pub fn generate_animation_css(config: &Config) -> String {
    let blocks = sorted(&config.steps)
        .into_iter()
        .map(Step::block)
        .collect::<Vec<_>>()
        .join("\n");
    format!(
        "@keyframes {NAME} {{\n{blocks}\n}}\n\n.animated-element {{\n  animation: {NAME} {}s {} {} {} {};\n}}",
        to_js_string(config.duration),
        config.timing.value(),
        iterations(&config.iteration_count),
        config.direction.value(),
        config.fill.value(),
    )
}

#[cfg(test)]
mod tests;
