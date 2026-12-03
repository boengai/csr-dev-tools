//! Gradient Generator's CSS, `main`'s `src/utils/gradient.ts` and the handlers
//! of `GradientGenerator.tsx`: a type, an angle and colour stops as a
//! `linear-gradient` or `radial-gradient` value, and what the controls do to
//! them. `main` builds the text with JavaScript's number-to-string, so every
//! number goes through `logic-aspect-ratio`'s `to_js_string`.

use std::cmp::Ordering;

use logic_aspect_ratio::{to_js_string, to_number};

/// The two kinds of gradient `main` offers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GradientType {
    #[default]
    Linear,
    Radial,
}

impl GradientType {
    /// The kinds, in the order `main`'s select lists them.
    pub const ALL: [Self; 2] = [Self::Linear, Self::Radial];

    /// The select's value for the kind: `main`'s `GradientType`.
    pub const fn value(self) -> &'static str {
        match self {
            Self::Linear => "linear",
            Self::Radial => "radial",
        }
    }

    /// What the select calls the kind.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Linear => "Linear",
            Self::Radial => "Radial",
        }
    }

    /// The kind a select value names, or `None` for any other text.
    pub fn from_value(value: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.value() == value)
    }
}

/// One colour stop. The id tells it apart from the others as the list is
/// edited, as `main`'s `_id` does; the position is a number, as on `main`:
/// whatever `Number` read from a box, which need not be inside the slider's
/// range.
#[derive(Clone, Debug, PartialEq)]
pub struct Stop {
    pub id: u32,
    pub color: String,
    pub position: f64,
}

/// What `main` draws for a gradient with no stops.
const FALLBACK_LINEAR: &str = "linear-gradient(0deg, #000 0%, #fff 100%)";
const FALLBACK_RADIAL: &str = "radial-gradient(circle, #000 0%, #fff 100%)";

/// The colours `main` gives a stop that is added, in turn.
pub const PALETTE: [&str; 8] = [
    "#667eea", "#764ba2", "#f093fb", "#f5576c", "#4facfe", "#00f2fe", "#43e97b", "#fa709a",
];

/// The angle every slider and the gradient start from, and the ends of the
/// angle slider and of each position slider.
pub const DEFAULT_ANGLE: f64 = 135.0;
pub const ANGLE_RANGE: (f64, f64) = (0.0, 360.0);
pub const POSITION_RANGE: (f64, f64) = (0.0, 100.0);

/// How few stops a gradient may be left with.
const LEAST_STOPS: usize = 2;

/// `Math.max(0, Math.min(high, value))`: a NaN stays NaN.
fn clamp(value: f64, high: f64) -> f64 {
    if value.is_nan() {
        value
    } else {
        value.clamp(0.0, high)
    }
}

/// The stops ordered by position, those at the same position in the order
/// they were given: `main`'s `[...stops].sort((a, b) => a.position - b.position)`.
/// Positions that are numbers are ordered by the standard stable sort. A NaN
/// is not ordered against anything, as there, and an order with one in it is
/// not one a standard sort may be given (it can panic), so a list with a NaN
/// is placed by insertion, which cannot.
fn by_position(stops: &[Stop]) -> Vec<&Stop> {
    let mut sorted: Vec<&Stop> = Vec::with_capacity(stops.len());
    if stops.iter().any(|stop| stop.position.is_nan()) {
        for stop in stops {
            let at = sorted.partition_point(|kept| {
                kept.position.partial_cmp(&stop.position) != Some(Ordering::Greater)
            });
            sorted.insert(at, stop);
        }
    } else {
        sorted.extend(stops);
        sorted.sort_by(|a, b| {
            a.position
                .partial_cmp(&b.position)
                .unwrap_or(Ordering::Equal)
        });
    }
    sorted
}

/// `generateGradientCss`: the value of a gradient, such as
/// `linear-gradient(135deg, #667eea 0%, #764ba2 100%)`. The angle and the
/// positions are held between their ends, the stops are listed by position,
/// and a radial gradient ignores the angle.
pub fn gradient_css(kind: GradientType, angle: f64, stops: &[Stop]) -> String {
    if stops.is_empty() {
        return match kind {
            GradientType::Radial => FALLBACK_RADIAL,
            GradientType::Linear => FALLBACK_LINEAR,
        }
        .to_owned();
    }
    let list = by_position(stops)
        .iter()
        .map(|stop| {
            let position = clamp(stop.position, POSITION_RANGE.1);
            format!("{} {}%", stop.color, to_js_string(position))
        })
        .collect::<Vec<_>>()
        .join(", ");
    match kind {
        GradientType::Radial => format!("radial-gradient(circle, {list})"),
        GradientType::Linear => {
            format!(
                "linear-gradient({}deg, {list})",
                to_js_string(clamp(angle, ANGLE_RANGE.1))
            )
        }
    }
}

/// The Tool's state, `main`'s `GradientConfig` with the stops' ids.
#[derive(Clone, Debug, PartialEq)]
pub struct Gradient {
    pub kind: GradientType,
    angle: f64,
    stops: Vec<Stop>,
    next_id: u32,
}

impl Default for Gradient {
    /// `main`'s `DEFAULT_GRADIENT`: linear, 135 degrees, from `#667eea` at 0
    /// to `#764ba2` at 100.
    fn default() -> Self {
        Self {
            kind: GradientType::Linear,
            angle: DEFAULT_ANGLE,
            stops: vec![
                Stop {
                    id: 0,
                    color: PALETTE[0].to_owned(),
                    position: 0.0,
                },
                Stop {
                    id: 1,
                    color: PALETTE[1].to_owned(),
                    position: 100.0,
                },
            ],
            next_id: 2,
        }
    }
}

impl Gradient {
    /// The default gradient, of another kind.
    pub fn of_kind(kind: GradientType) -> Self {
        Self {
            kind,
            ..Self::default()
        }
    }

    /// What the angle slider holds, as `main` shows it: `String(angle)`.
    pub fn angle_text(&self) -> String {
        to_js_string(self.angle)
    }

    /// `main`'s angle handler: the angle becomes `Number(text)`, and text that
    /// is not a number is dropped. An empty box is 0.
    pub fn set_angle(&mut self, text: &str) {
        let angle = to_number(text);
        if !angle.is_nan() {
            self.angle = angle;
        }
    }

    /// The stops, in the order they were added.
    pub fn stops(&self) -> &[Stop] {
        &self.stops
    }

    /// What a stop's slider holds: `String(position)`.
    pub fn position_text(&self, index: usize) -> String {
        self.stops
            .get(index)
            .map_or_else(String::new, |stop| to_js_string(stop.position))
    }

    /// `main`'s stop colour handler.
    pub fn set_color(&mut self, index: usize, color: &str) {
        if let Some(stop) = self.stops.get_mut(index) {
            color.clone_into(&mut stop.color);
        }
    }

    /// `main`'s stop position handler: like the angle's, `Number(text)`, and
    /// text that is not a number is dropped.
    pub fn set_position(&mut self, index: usize, text: &str) {
        let position = to_number(text);
        if position.is_nan() {
            return;
        }
        if let Some(stop) = self.stops.get_mut(index) {
            stop.position = position;
        }
    }

    /// `main`'s "+ Add Stop": a stop at 50 with the next colour of the
    /// palette, counted by the stops there are.
    pub fn add_stop(&mut self) {
        self.stops.push(Stop {
            id: self.next_id,
            color: PALETTE[self.stops.len() % PALETTE.len()].to_owned(),
            position: 50.0,
        });
        self.next_id += 1;
    }

    /// Whether a stop can be taken away: `main` keeps two.
    pub const fn can_remove(&self) -> bool {
        self.stops.len() > LEAST_STOPS
    }

    /// `main`'s remove button: it does nothing at two stops.
    pub fn remove_stop(&mut self, index: usize) {
        if self.can_remove() && index < self.stops.len() {
            self.stops.remove(index);
        }
    }

    /// The value of the gradient.
    pub fn css(&self) -> String {
        gradient_css(self.kind, self.angle, &self.stops)
    }

    /// The text of the output cell: the value as a declaration.
    pub fn declaration(&self) -> String {
        Self::declaration_of(&self.css())
    }

    /// The declaration of a value that [`Self::css`] already gave, for a caller
    /// that needs both and would not sort the stops twice.
    pub fn declaration_of(css: &str) -> String {
        format!("background: {css};")
    }
}

#[cfg(test)]
mod tests;
