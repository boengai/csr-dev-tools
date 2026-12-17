//! Flexbox Playground's CSS, `main`'s `src/utils/flexbox.ts` and the handlers
//! of `FlexboxPlayground.tsx`: a flex container's direction, justification,
//! alignment, wrap and gap, its items' grow, shrink and order, the CSS to copy,
//! and what the controls do to them. `main` builds the text with JavaScript's
//! number-to-string, so every number goes through `logic-aspect-ratio`'s
//! `to_js_string`.

mod keywords;

pub use keywords::{Align, Direction, Justify, Wrap};

use logic_aspect_ratio::{to_js_string, to_number};

/// The lowest and highest value of the gap slider.
pub const GAP_RANGE: (f64, f64) = (0.0, 64.0);

/// The fewest items the playground keeps, and the most it adds.
pub const ITEMS_RANGE: (usize, usize) = (3, 10);

/// One of an item's three numbers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Field {
    Grow,
    Shrink,
    Order,
}

impl Field {
    /// The fields, in the order `main` lists them.
    pub const ALL: [Self; 3] = [Self::Grow, Self::Shrink, Self::Order];

    /// The CSS property, which is also the slider's label.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Grow => "flex-grow",
            Self::Shrink => "flex-shrink",
            Self::Order => "order",
        }
    }

    /// The lowest and highest value of the field's slider.
    pub const fn range(self) -> (f64, f64) {
        match self {
            Self::Grow | Self::Shrink => (0.0, 10.0),
            Self::Order => (-10.0, 10.0),
        }
    }
}

/// `main`'s `FlexboxItemProps`: a number each, which need not be inside its
/// slider's range, since `Number` reads whatever a box holds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Item {
    grow: f64,
    shrink: f64,
    order: f64,
}

impl Default for Item {
    /// `DEFAULT_ITEM`.
    fn default() -> Self {
        Self {
            grow: 0.0,
            shrink: 1.0,
            order: 0.0,
        }
    }
}

impl Item {
    /// What the field holds, as a number.
    pub const fn get(self, field: Field) -> f64 {
        match field {
            Field::Grow => self.grow,
            Field::Shrink => self.shrink,
            Field::Order => self.order,
        }
    }

    /// What the field's slider holds, and the preview's style takes: `String(n)`.
    pub fn text(self, field: Field) -> String {
        to_js_string(self.get(field))
    }

    /// `main`'s item rule: the numbers of one item, one declaration to a line.
    fn css(self) -> String {
        Field::ALL
            .map(|field| format!("  {}: {};", field.label(), self.text(field)))
            .join("\n")
    }
}

/// The playground's state: `main`'s `FlexboxContainerProps`, its items and the
/// one selected. The gap is a number, as on `main`: whatever `Number` read
/// from a box, which need not be inside the slider's range.
#[derive(Clone, Debug, PartialEq)]
pub struct Flexbox {
    pub direction: Direction,
    pub justify_content: Justify,
    pub align_items: Align,
    pub wrap: Wrap,
    gap: f64,
    items: Vec<Item>,
    selected: Option<usize>,
}

impl Default for Flexbox {
    /// `DEFAULT_CONTAINER` and three `DEFAULT_ITEM`s, none selected.
    fn default() -> Self {
        Self {
            direction: Direction::default(),
            justify_content: Justify::default(),
            align_items: Align::default(),
            wrap: Wrap::default(),
            gap: 8.0,
            items: vec![Item::default(); ITEMS_RANGE.0],
            selected: None,
        }
    }
}

impl Flexbox {
    /// `main`'s `onChange`: `Number(val)`, ignored when it is NaN, so an empty
    /// box is 0 and a lone minus changes nothing.
    pub fn set_gap(&mut self, text: &str) {
        let parsed = to_number(text);
        if !parsed.is_nan() {
            self.gap = parsed;
        }
    }

    /// What the gap slider holds: `String(gap)`.
    pub fn gap_text(&self) -> String {
        to_js_string(self.gap)
    }

    /// The gap as the preview writes it, `${gap}px`, whatever the number: a
    /// negative gap is not a length, and the browser drops it from the preview.
    pub fn gap_css(&self) -> String {
        format!("{}px", self.gap_text())
    }

    /// The items, in order.
    pub fn items(&self) -> &[Item] {
        &self.items
    }

    /// The "+" button: one more item, up to ten.
    pub fn add_item(&mut self) {
        if self.items.len() < ITEMS_RANGE.1 {
            self.items.push(Item::default());
        }
    }

    /// The "−" button: the last item goes, down to three, and the selection
    /// goes with it when it was the one that went.
    pub fn remove_item(&mut self) {
        if self.items.len() > ITEMS_RANGE.0 {
            self.items.pop();
            if self.selected.is_some_and(|index| index >= self.items.len()) {
                self.selected = None;
            }
        }
    }

    /// A click on item `index`: selects it, or deselects it when it was the one.
    /// An index with no item selects nothing, as a click on no button.
    pub fn toggle(&mut self, index: usize) {
        if index >= self.items.len() {
            return;
        }
        self.selected = if self.selected == Some(index) {
            None
        } else {
            Some(index)
        };
    }

    /// The selected item and its place, for the panel under the controls.
    pub fn selected(&self) -> Option<(usize, Item)> {
        let index = self.selected?;
        Some((index, *self.items.get(index)?))
    }

    /// Whether item `index` is the selected one.
    pub fn is_selected(&self, index: usize) -> bool {
        self.selected == Some(index)
    }

    /// `main`'s `updateItem`: `Number(value)` into the field of item `index`,
    /// ignored when it is NaN.
    pub fn set_item(&mut self, index: usize, field: Field, text: &str) {
        let parsed = to_number(text);
        if parsed.is_nan() {
            return;
        }
        if let Some(item) = self.items.get_mut(index) {
            match field {
                Field::Grow => item.grow = parsed,
                Field::Shrink => item.shrink = parsed,
                Field::Order => item.order = parsed,
            }
        }
    }

    /// `generateFlexboxCss`'s container: the declarations, one to a line, the
    /// gap held at 0 or more.
    pub fn container_css(&self) -> String {
        let gap = self.gap.max(0.0);
        [
            "  display: flex;".to_owned(),
            format!("  flex-direction: {};", self.direction.value()),
            format!("  justify-content: {};", self.justify_content.value()),
            format!("  align-items: {};", self.align_items.value()),
            format!("  flex-wrap: {};", self.wrap.value()),
            format!("  gap: {}px;", to_js_string(gap)),
        ]
        .join("\n")
    }

    /// The CSS the page shows and copies: the container's rule, then a rule
    /// for each item, a blank line between them.
    pub fn css(&self) -> String {
        let items = self
            .items
            .iter()
            .enumerate()
            .map(|(index, item)| rule(&format!(".item-{}", index + 1), &item.css()));
        std::iter::once(rule(".container", &self.container_css()))
            .chain(items)
            .collect::<Vec<_>>()
            .join("\n\n")
    }
}

/// A rule for `selector` around `declarations`.
fn rule(selector: &str, declarations: &str) -> String {
    format!("{selector} {{\n{declarations}\n}}")
}

#[cfg(test)]
mod tests;
