//! The option a person sets, and how it is drawn.

use dioxus::prelude::*;
use logic_uuid::COUNT;
use serde::{Deserialize, Serialize};
use ui::primitives::slider::Slider;
use ui::shells::generator::Edit;

/// What is saved under the Tool's key. `main`'s count is a number: text in its
/// place is not an option, and takes the default.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct Uuid {
    pub(crate) count: f64,
}

impl Default for Uuid {
    fn default() -> Self {
        Self { count: 1.0 }
    }
}

/// `Number(text)`, which the slider's number box hands over as text: an empty
/// box is 0, and a text that is no number changes nothing.
pub(crate) fn number(text: &str) -> Option<f64> {
    match text.trim() {
        "" => Some(0.0),
        digits => digits.parse().ok().filter(|count: &f64| count.is_finite()),
    }
}

/// Sets the count to what the number box holds, if that is a number.
fn set_count(set: Callback<Edit<Uuid>>, text: &str) {
    if let Some(count) = number(text) {
        set.call(Box::new(move |uuid: &mut Uuid| uuid.count = count));
    }
}

/// Count, from 1 to 100.
pub(crate) fn draw(options: &Uuid, set: Callback<Edit<Uuid>>) -> Element {
    rsx! {
        Slider {
            label: "Count",
            min: f64::from(COUNT.0),
            max: f64::from(COUNT.1),
            value: options.count.to_string(),
            on_change: move |text: String| set_count(set, &text),
        }
    }
}
