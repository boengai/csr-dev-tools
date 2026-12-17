//! The Tool's state, and what its controls do to it.

use logic_aspect_ratio::{to_js_string, to_number};

use crate::{
    Config, Direction, Field, Fill, MIN_STEPS, PERCENTS, Step, Timing, generate_animation_css,
};

/// The Tool's state: the config, how many times the preview has been restarted
/// (`main`'s `animKey`, which remounts the preview) and whether it is playing.
#[derive(Clone, Debug, PartialEq)]
pub struct Animation {
    config: Config,
    restarts: u32,
    playing: bool,
}

impl Default for Animation {
    fn default() -> Self {
        Self {
            config: Config::default(),
            restarts: 0,
            playing: true,
        }
    }
}

impl Animation {
    pub const fn config(&self) -> &Config {
        &self.config
    }

    /// The keyframes, from 0% up.
    pub fn steps(&self) -> &[Step] {
        &self.config.steps
    }

    /// How often the preview has been started over: it is drawn afresh each
    /// time this changes, which starts its animation again.
    pub const fn restarts(&self) -> u32 {
        self.restarts
    }

    pub const fn is_playing(&self) -> bool {
        self.playing
    }

    /// The CSS the page shows and copies.
    pub fn css(&self) -> String {
        generate_animation_css(&self.config)
    }

    /// What the duration slider holds: `String(duration)`.
    pub fn duration_text(&self) -> String {
        to_js_string(self.config.duration)
    }

    fn restart_preview(&mut self) {
        self.restarts += 1;
    }

    /// The duration slider: `Number(text)`, kept even when it is NaN.
    pub fn set_duration(&mut self, text: &str) {
        self.config.duration = to_number(text);
        self.restart_preview();
    }

    pub fn set_timing(&mut self, timing: Timing) {
        self.config.timing = timing;
        self.restart_preview();
    }

    pub fn set_direction(&mut self, direction: Direction) {
        self.config.direction = direction;
        self.restart_preview();
    }

    pub fn set_fill(&mut self, fill: Fill) {
        self.config.fill = fill;
        self.restart_preview();
    }

    /// The iteration count box, kept as typed.
    pub fn set_iteration_count(&mut self, text: &str) {
        text.clone_into(&mut self.config.iteration_count);
        self.restart_preview();
    }

    /// A slider of keyframe `index`: `Number(text)`, kept even when it is NaN.
    /// An index with no keyframe changes nothing, but the preview restarts, as
    /// it does on `main`.
    pub fn set_step(&mut self, index: usize, field: Field, text: &str) {
        if let Some(step) = self.config.steps.get_mut(index) {
            step.set(field, to_number(text));
        }
        self.restart_preview();
    }

    /// The colour picker of keyframe `index`.
    pub fn set_color(&mut self, index: usize, color: &str) {
        if let Some(step) = self.config.steps.get_mut(index) {
            color.clone_into(&mut step.background_color);
        }
        self.restart_preview();
    }

    /// The percentages with no keyframe yet, the ones that get a button.
    pub fn addable(&self) -> Vec<u8> {
        PERCENTS
            .into_iter()
            .filter(|percent| {
                self.config
                    .steps
                    .iter()
                    .all(|step| step.percent != *percent)
            })
            .collect()
    }

    /// A button that adds a keyframe at `percent`, kept in order. A percentage
    /// that has one, or is not one of [`PERCENTS`], adds nothing: `main` draws
    /// no button for it.
    pub fn add_step(&mut self, percent: u8) {
        if !self.addable().contains(&percent) {
            return;
        }
        self.config.steps.push(Step::new(percent));
        self.config.steps.sort_by_key(|step| step.percent);
        self.restart_preview();
    }

    /// The remove button of keyframe `index`, which `main` draws only while
    /// there are more than two, and which is not there for an index with none.
    pub fn remove_step(&mut self, index: usize) {
        if self.config.steps.len() <= MIN_STEPS || index >= self.config.steps.len() {
            return;
        }
        self.config.steps.remove(index);
        self.restart_preview();
    }

    /// The Pause / Play button.
    pub fn toggle_playing(&mut self) {
        self.playing = !self.playing;
    }

    /// The Restart button: plays again from the start.
    pub fn restart(&mut self) {
        self.restart_preview();
        self.playing = true;
    }
}
