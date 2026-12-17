//! The options a person sets, and how they are drawn.

use dioxus::prelude::*;
use logic_lorem_ipsum::{COUNT, Unit};
use serde::{Deserialize, Serialize};
use ui::primitives::checkbox::Checkbox;
use ui::primitives::select::{Select, SelectOption};
use ui::primitives::slider::Slider;
use ui::shells::generator::Edit;

/// What is saved under the Tool's key, in the order `main` saves it. Its count
/// is a number and its unit one of three: text in the count's place, or a unit
/// that is none of them, is not an option, and takes the default.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Lorem {
    pub(crate) count: f64,
    #[serde(rename = "startWithLorem")]
    pub(crate) opener: bool,
    pub(crate) unit: Unit,
}

impl Default for Lorem {
    fn default() -> Self {
        Self {
            count: 3.0,
            opener: true,
            unit: Unit::Paragraphs,
        }
    }
}

impl Lorem {
    /// Takes what the number box holds as the count, if it is a number.
    pub(crate) fn type_count(&mut self, text: &str) {
        if let Some(count) = number(text) {
            self.count = count;
        }
    }
}

/// The units, in the order `main`'s select lists them.
const UNITS: [(Unit, &str, &str); 3] = [
    (Unit::Paragraphs, "paragraphs", "Paragraphs"),
    (Unit::Sentences, "sentences", "Sentences"),
    (Unit::Words, "words", "Words"),
];

/// The unit a select value names.
pub(crate) fn unit_of(value: &str) -> Option<Unit> {
    UNITS
        .iter()
        .find(|(_, key, _)| *key == value)
        .map(|(unit, ..)| *unit)
}

/// The select value of a unit.
pub(crate) fn key_of(unit: Unit) -> &'static str {
    UNITS
        .iter()
        .find(|(of, ..)| *of == unit)
        .map_or("", |(_, key, _)| key)
}

/// `Number(text)`, which the slider's number box hands over as text: an empty
/// box is 0, and a text that is no number changes nothing.
pub(crate) fn number(text: &str) -> Option<f64> {
    match text.trim() {
        "" => Some(0.0),
        digits => digits.parse().ok().filter(|count: &f64| count.is_finite()),
    }
}

const UNIT_ID: &str = "lorem-ipsum-unit";
const OPENER_ID: &str = "start-with-lorem";

/// Count, from 1 to 50, then the unit, then whether to start with the opener.
pub(crate) fn draw(options: &Lorem, set: Callback<Edit<Lorem>>) -> Element {
    let units = UNITS
        .iter()
        .map(|(_, key, label)| SelectOption::new(*key, *label))
        .collect::<Vec<_>>();
    rsx! {
        Slider {
            label: "Count",
            min: f64::from(COUNT.0),
            max: f64::from(COUNT.1),
            value: options.count.to_string(),
            on_change: move |text: String| {
                set.call(Box::new(move |options: &mut Lorem| options.type_count(&text)));
            },
        }
        fieldset { class: "flex w-full flex-col gap-1",
            label {
                class: "flex min-h-8 shrink-0 items-center pl-2 text-gray-100",
                r#for: UNIT_ID,
                id: "{UNIT_ID}-label",
                "Unit"
            }
            Select {
                id: UNIT_ID,
                options: units,
                value: Some(key_of(options.unit).to_owned()),
                on_change: move |value: String| {
                    if let Some(unit) = unit_of(&value) {
                        set.call(Box::new(move |options: &mut Lorem| options.unit = unit));
                    }
                },
            }
        }
        label {
            class: "flex items-center gap-2 text-body-sm text-gray-400",
            r#for: OPENER_ID,
            Checkbox {
                checked: options.opener,
                id: OPENER_ID,
                on_change: move |on: bool| {
                    set.call(Box::new(move |options: &mut Lorem| options.opener = on));
                },
            }
            "Start with \"Lorem ipsum dolor sit amet...\""
        }
    }
}
