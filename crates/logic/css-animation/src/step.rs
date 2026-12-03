//! A keyframe: the numbers and the colour it holds at one percentage.

use logic_aspect_ratio::to_js_string;

/// The colour of a keyframe that has just been added, and of the default ones.
pub(crate) const DEFAULT_COLOR: &str = "#6366f1";

/// One of the numbers a keyframe holds, each with a slider.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Field {
    TranslateX,
    TranslateY,
    Rotate,
    Scale,
    Opacity,
}

impl Field {
    /// The fields, in the order `main` lists them.
    pub const ALL: [Self; 5] = [
        Self::TranslateX,
        Self::TranslateY,
        Self::Rotate,
        Self::Scale,
        Self::Opacity,
    ];

    /// The slider's label.
    pub const fn label(self) -> &'static str {
        match self {
            Self::TranslateX => "Translate X",
            Self::TranslateY => "Translate Y",
            Self::Rotate => "Rotate",
            Self::Scale => "Scale",
            Self::Opacity => "Opacity",
        }
    }

    /// The lowest and highest value of the field's slider.
    pub const fn range(self) -> (f64, f64) {
        match self {
            Self::TranslateX | Self::TranslateY => (-200.0, 200.0),
            Self::Rotate => (0.0, 360.0),
            Self::Scale => (0.1, 3.0),
            Self::Opacity => (0.0, 1.0),
        }
    }

    /// The step of the field's slider.
    pub const fn step(self) -> f64 {
        match self {
            Self::Scale => 0.1,
            Self::Opacity => 0.01,
            Self::TranslateX | Self::TranslateY | Self::Rotate => 1.0,
        }
    }
}

/// `main`'s `KeyframeStep`: the state of the element at one percentage. The
/// numbers need not be inside their sliders' ranges, since `Number` reads
/// whatever a box holds.
#[derive(Clone, Debug, PartialEq)]
pub struct Step {
    pub background_color: String,
    pub opacity: f64,
    pub percent: u8,
    pub rotate: f64,
    pub scale: f64,
    pub translate_x: f64,
    pub translate_y: f64,
}

impl Step {
    /// `createKeyframe`: the colour `#6366f1`, fully opaque and not moved,
    /// turned or scaled.
    pub fn new(percent: u8) -> Self {
        Self {
            background_color: DEFAULT_COLOR.to_owned(),
            opacity: 1.0,
            percent,
            rotate: 0.0,
            scale: 1.0,
            translate_x: 0.0,
            translate_y: 0.0,
        }
    }

    /// What `field` holds.
    pub const fn get(&self, field: Field) -> f64 {
        match field {
            Field::TranslateX => self.translate_x,
            Field::TranslateY => self.translate_y,
            Field::Rotate => self.rotate,
            Field::Scale => self.scale,
            Field::Opacity => self.opacity,
        }
    }

    /// What `field`'s slider holds: `String(n)`.
    pub fn text(&self, field: Field) -> String {
        to_js_string(self.get(field))
    }

    pub(crate) fn set(&mut self, field: Field, value: f64) {
        match field {
            Field::TranslateX => self.translate_x = value,
            Field::TranslateY => self.translate_y = value,
            Field::Rotate => self.rotate = value,
            Field::Scale => self.scale = value,
            Field::Opacity => self.opacity = value,
        }
    }

    /// `buildTransformString`.
    pub fn transform(&self) -> String {
        format!(
            "translateX({}px) translateY({}px) rotate({}deg) scale({})",
            self.text(Field::TranslateX),
            self.text(Field::TranslateY),
            self.text(Field::Rotate),
            self.text(Field::Scale),
        )
    }

    /// `formatKeyframeBlock`.
    pub(crate) fn block(&self) -> String {
        format!(
            "  {}% {{\n    opacity: {};\n    transform: {};\n    background-color: {};\n  }}",
            self.percent,
            self.text(Field::Opacity),
            self.transform(),
            self.background_color,
        )
    }
}
