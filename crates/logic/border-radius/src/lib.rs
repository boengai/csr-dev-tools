//! Border Radius Generator's CSS, `main`'s `src/utils/border-radius.ts` and
//! the handlers of `BorderRadiusGenerator.tsx`: four corners, each with a
//! horizontal and a vertical radius, as a `border-radius` value, and what a
//! number typed into one of the sliders does to them. `main` builds the text
//! with JavaScript's number-to-string, so every number goes through
//! `logic-aspect-ratio`'s `to_js_string`.

use logic_aspect_ratio::{to_js_string, to_number};

/// A corner of the box, in the order `border-radius` lists them: clockwise
/// from the top left.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Corner {
    TopLeft,
    TopRight,
    BottomRight,
    BottomLeft,
}

/// Which of a corner's two radii: the elliptical `border-radius` has a
/// horizontal one and, after the slash, a vertical one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Axis {
    Horizontal,
    Vertical,
}

impl Corner {
    /// The corners, in the order `main` lays out their sliders.
    pub const ALL: [Self; 4] = [
        Self::TopLeft,
        Self::TopRight,
        Self::BottomRight,
        Self::BottomLeft,
    ];

    /// The name `main` gives the corner's sliders, before the axis.
    pub const fn name(self) -> &'static str {
        match self {
            Self::TopLeft => "Top Left",
            Self::TopRight => "Top Right",
            Self::BottomRight => "Bottom Right",
            Self::BottomLeft => "Bottom Left",
        }
    }

    const fn index(self) -> usize {
        match self {
            Self::TopLeft => 0,
            Self::TopRight => 1,
            Self::BottomRight => 2,
            Self::BottomLeft => 3,
        }
    }
}

/// The lowest and highest value of every slider.
pub const RANGE: (f64, f64) = (0.0, 100.0);

/// The radii, `main`'s `BorderRadiusConfig`. The numbers are numbers, as on
/// `main`: whatever `Number` read from a box, which need not be inside the
/// slider's range, and may be NaN.
#[derive(Clone, Debug, PartialEq)]
pub struct BorderRadius {
    /// Whether each corner has a vertical radius of its own.
    pub asymmetric: bool,
    horizontal: [f64; 4],
    vertical: [f64; 4],
}

impl Default for BorderRadius {
    /// `main`'s `DEFAULT_BORDER_RADIUS`: 8 everywhere.
    fn default() -> Self {
        Self {
            asymmetric: false,
            horizontal: [8.0; 4],
            vertical: [8.0; 4],
        }
    }
}

impl BorderRadius {
    /// The radii of the four corners, in [`Corner::ALL`] order: the horizontal
    /// ones and the vertical ones.
    pub const fn new(asymmetric: bool, horizontal: [f64; 4], vertical: [f64; 4]) -> Self {
        Self {
            asymmetric,
            horizontal,
            vertical,
        }
    }

    /// The label of a corner's slider: `main` adds ` H` to the horizontal
    /// one while the corners are asymmetric, and always ` V` to the vertical.
    pub fn label(&self, corner: Corner, axis: Axis) -> String {
        let name = corner.name();
        match axis {
            Axis::Horizontal if self.asymmetric => format!("{name} H"),
            Axis::Horizontal => name.to_owned(),
            Axis::Vertical => format!("{name} V"),
        }
    }

    /// What the slider holds, as `main` shows it: `String(value)`.
    pub fn text(&self, corner: Corner, axis: Axis) -> String {
        to_js_string(self.radii(axis)[corner.index()])
    }

    fn radii(&self, axis: Axis) -> &[f64; 4] {
        match axis {
            Axis::Horizontal => &self.horizontal,
            Axis::Vertical => &self.vertical,
        }
    }

    /// `main`'s `update(key, Number(value))`: the radius becomes `Number(text)`.
    /// An empty box is 0, and text that is not a number, a lone minus, is
    /// kept as NaN: `main` has no guard.
    pub fn set(&mut self, corner: Corner, axis: Axis, text: &str) {
        let radii = match axis {
            Axis::Horizontal => &mut self.horizontal,
            Axis::Vertical => &mut self.vertical,
        };
        radii[corner.index()] = to_number(text);
    }

    /// `generateBorderRadiusCss` without its `border-radius: ` and `;`: the
    /// value, such as `10px 20px / 5px 15px`. The vertical radii follow a
    /// slash only when the corners are asymmetric and they differ from the
    /// horizontal ones.
    #[expect(
        clippy::float_cmp,
        reason = "main compares the radii with `!==`: exactly, a NaN never equal to anything"
    )]
    pub fn css(&self) -> String {
        let (h, v) = (self.horizontal, self.vertical);
        if self.asymmetric && h != v {
            format!("{} / {}", collapse(h), collapse(v))
        } else {
            collapse(h)
        }
    }

    /// The text of the output cell: the value as a declaration.
    pub fn declaration(&self) -> String {
        format!("border-radius: {};", self.css())
    }
}

/// The shortest `border-radius` list for four radii: one value when all are
/// the same, two when opposite corners are, three when only the top right and
/// bottom left are, else four. Compared as numbers, so a NaN is never the
/// same as another.
#[expect(
    clippy::float_cmp,
    reason = "main compares the radii with `===`: exactly, a NaN never equal to anything"
)]
fn collapse(vals: [f64; 4]) -> String {
    let [a, b, c, d] = vals.map(to_js_string);
    if vals[0] == vals[1] && vals[1] == vals[2] && vals[2] == vals[3] {
        format!("{a}px")
    } else if vals[0] == vals[2] && vals[1] == vals[3] {
        format!("{a}px {b}px")
    } else if vals[1] == vals[3] {
        format!("{a}px {b}px {c}px")
    } else {
        format!("{a}px {b}px {c}px {d}px")
    }
}

#[cfg(test)]
mod tests;
