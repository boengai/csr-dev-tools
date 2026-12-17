//! Grid Playground's CSS, `main`'s `src/utils/css-grid.ts` and the handlers of
//! `GridPlayground.tsx`: a grid container's column and row templates, gap and
//! alignment as the CSS to copy, and what the gap and item sliders do to
//! their numbers. `main` builds the text with JavaScript's number-to-string,
//! so every number goes through `logic-aspect-ratio`'s `to_js_string`.

use logic_aspect_ratio::{to_js_string, to_number};

/// The colours `main` gives the preview's items, in turn: `ITEM_COLORS` in
/// `GridPlayground.tsx` (and in `FlexboxPlayground.tsx`).
pub const ITEM_COLORS: [&str; 10] = [
    "#ef4444", "#f97316", "#eab308", "#22c55e", "#3b82f6", "#8b5cf6", "#ec4899", "#06b6d4",
    "#10b981", "#f43f5e",
];

/// The colour of the preview's item at `index`, counted from 0.
pub const fn item_color(index: usize) -> &'static str {
    ITEM_COLORS[index % ITEM_COLORS.len()]
}

/// The lowest and highest value of the gap slider.
pub const GAP_RANGE: (f64, f64) = (0.0, 48.0);

/// The lowest and highest value of the item slider.
pub const ITEMS_RANGE: (f64, f64) = (1.0, 12.0);

/// The most items the preview draws. `main` draws as many as the number box
/// holds, up to what an array can, and a box that was typed a few more digits
/// than the slider's end would freeze the page: a count past this draws this
/// many.
pub const MAX_ITEMS: u16 = 1000;

/// A value of `justify-items` or `align-items`: the four `main`'s selects offer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Align {
    Start,
    Center,
    End,
    #[default]
    Stretch,
}

impl Align {
    /// The values, in the order `main`'s selects list them.
    pub const ALL: [Self; 4] = [Self::Start, Self::Center, Self::End, Self::Stretch];

    /// The CSS keyword, which is also what the select's option is called.
    pub const fn value(self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::Center => "center",
            Self::End => "end",
            Self::Stretch => "stretch",
        }
    }

    /// The value a select option names, or `None` for any other text.
    pub fn from_value(value: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|align| align.value() == value)
    }
}

/// The playground's state: `main`'s `GridContainerProps` and its item count.
/// The templates are the visitor's own text, kept as typed. The gap and the
/// count are numbers, as on `main`: whatever `Number` read from a box, which
/// need not be inside the slider's range, and may be NaN.
#[derive(Clone, Debug, PartialEq)]
pub struct Grid {
    pub columns: String,
    pub rows: String,
    pub justify_items: Align,
    pub align_items: Align,
    gap: f64,
    items: f64,
}

impl Default for Grid {
    /// `main`'s `DEFAULT_GRID_CONTAINER`, and six items.
    fn default() -> Self {
        Self {
            columns: "1fr 1fr 1fr".to_owned(),
            rows: "auto auto".to_owned(),
            justify_items: Align::Stretch,
            align_items: Align::Stretch,
            gap: 8.0,
            items: 6.0,
        }
    }
}

impl Grid {
    /// A grid with these templates and alignments, and the default gap and
    /// item count.
    pub fn new(columns: &str, rows: &str, justify_items: Align, align_items: Align) -> Self {
        Self {
            columns: columns.to_owned(),
            rows: rows.to_owned(),
            justify_items,
            align_items,
            ..Self::default()
        }
    }

    /// `main`'s `update({ gap: Number(val) })`: an empty box is 0, and text
    /// that is not a number, a lone minus, is kept as NaN: `main` has no guard.
    pub fn set_gap(&mut self, text: &str) {
        self.gap = to_number(text);
    }

    /// `main`'s `setItemCount(Number(val))`, kept as the gap is.
    pub fn set_items(&mut self, text: &str) {
        self.items = to_number(text);
    }

    /// What the gap slider holds, as `main` shows it: `String(gap)`.
    pub fn gap_text(&self) -> String {
        to_js_string(self.gap)
    }

    /// What the item slider holds: `String(itemCount)`.
    pub fn items_text(&self) -> String {
        to_js_string(self.items)
    }

    /// The gap slider's label, `Gap: ${gap}px`.
    pub fn gap_label(&self) -> String {
        format!("Gap: {}", self.gap_css())
    }

    /// The item slider's label, `Items: ${itemCount}`.
    pub fn items_label(&self) -> String {
        format!("Items: {}", self.items_text())
    }

    /// The gap as the preview and the CSS write it, `${gap}px`. A NaN gives
    /// `NaNpx`, which the browser drops from the preview.
    pub fn gap_css(&self) -> String {
        format!("{}px", to_js_string(self.gap))
    }

    /// How many items the preview draws: `Array.from({ length: itemCount })`
    /// reads the length as `ToLength` does, so NaN and anything below 1 are
    /// none, up to [`MAX_ITEMS`].
    pub fn item_count(&self) -> usize {
        if self.items >= 1.0 {
            // Truncating is the point: a fraction is never a whole item.
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "at least 1, and held to MAX_ITEMS before the cast"
            )]
            let count = self.items.min(f64::from(MAX_ITEMS)) as usize;
            count
        } else {
            0
        }
    }

    /// `generateGridCss`: the container's declarations, one to a line. A
    /// template loses the characters that could close or open a rule, as
    /// `sanitizeGridTrack` does. The preview never reads this text: it gets
    /// the templates as typed, as CSS property values.
    pub fn css(&self) -> String {
        [
            "display: grid;".to_owned(),
            format!("grid-template-columns: {};", sanitized(&self.columns)),
            format!("grid-template-rows: {};", sanitized(&self.rows)),
            format!("gap: {};", self.gap_css()),
            format!("justify-items: {};", self.justify_items.value()),
            format!("align-items: {};", self.align_items.value()),
        ]
        .join("\n")
    }
}

/// `sanitizeGridTrack`: the text without any of `; { } \ < >`.
fn sanitized(value: &str) -> String {
    value
        .chars()
        .filter(|c| !matches!(c, ';' | '{' | '}' | '\\' | '<' | '>'))
        .collect()
}

#[cfg(test)]
mod tests;
