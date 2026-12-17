//! Every case of `main`'s `src/utils/css-animation.spec.ts`, and what the
//! handlers and the preview of `CssAnimationBuilder.tsx` do. The differential
//! test against `main`'s own function is `tests/javascript.rs`.

use super::*;

/// A step with every number given, as the spec writes its steps.
fn step(percent: u8, opacity: f64, rotate: f64, scale: f64, x: f64, y: f64) -> Step {
    Step {
        background_color: "#000".to_owned(),
        opacity,
        percent,
        rotate,
        scale,
        translate_x: x,
        translate_y: y,
    }
}

/// The default config with other steps.
fn with_steps(steps: Vec<Step>) -> Config {
    Config {
        steps,
        ..Config::default()
    }
}

/// A state that has been told what a visitor did to its sliders and selects.
fn animation() -> Animation {
    Animation::default()
}

mod css;
mod iterations;
mod preview;
mod state;
