//! What the preview wears, as `main`'s `previewStyle` writes it: the keyframes
//! the preview's animation runs, and the `animation` it is given. `main` makes
//! one stylesheet text of both. Here they stay apart, so that the keyframes
//! can be built through the CSSOM and the `animation` set as a style property.

use logic_aspect_ratio::{to_js_string, to_number};

use crate::{Animation, Step, sorted};

/// The name of the preview's animation.
pub const PREVIEW_NAME: &str = "csr-anim-preview";

/// One keyframe of the preview: the percentage and the three values it sets.
#[derive(Clone, Debug, PartialEq)]
pub struct Frame {
    pub percent: u8,
    pub opacity: String,
    pub transform: String,
    pub background_color: String,
}

impl Frame {
    fn of(step: &Step) -> Self {
        Self {
            percent: step.percent,
            opacity: step.text(crate::Field::Opacity),
            transform: step.transform(),
            background_color: step.background_color.clone(),
        }
    }
}

/// The iteration count the preview writes: `infinite`, or the text as typed
/// when it reads as a number above zero (so `0x10` and `5.` reach the browser
/// as typed, and it drops the `animation` that holds them), or `1`.
pub(crate) fn preview_iterations(text: &str) -> &str {
    if text == "infinite" || to_number(text) > 0.0 {
        text
    } else {
        "1"
    }
}

impl Animation {
    /// The keyframes of the preview, from 0% up.
    pub fn preview_frames(&self) -> Vec<Frame> {
        sorted(&self.config().steps)
            .into_iter()
            .map(Frame::of)
            .collect()
    }

    /// The preview's `animation`, `main`'s shorthand.
    pub fn preview_animation(&self) -> String {
        format!(
            "{PREVIEW_NAME} {}s {} {} {} {}",
            to_js_string(self.config().duration),
            self.config().timing.value(),
            preview_iterations(&self.config().iteration_count),
            self.config().direction.value(),
            self.config().fill.value(),
        )
    }

    /// The preview's `animation-play-state`.
    pub const fn play_state(&self) -> &'static str {
        if self.is_playing() {
            "running"
        } else {
            "paused"
        }
    }

    /// The preview square's own background, the first keyframe's colour.
    pub fn preview_color(&self) -> &str {
        self.steps()
            .first()
            .map_or(crate::step::DEFAULT_COLOR, |step| &step.background_color)
    }
}
