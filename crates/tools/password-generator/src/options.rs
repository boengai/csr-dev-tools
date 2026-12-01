//! The options a person sets, and how they are drawn.

use dioxus::prelude::*;
use logic_password::{COUNT, LENGTH, Set};
use serde::{Deserialize, Serialize};
use ui::components::toggle_button::ToggleButton;
use ui::primitives::slider::Slider;

/// What is saved under the Tool's key. The fields are in the order `main`
/// saves them, and its numbers are numbers: text in their place is not an
/// option, and takes the default.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "the four character sets are four fields of the saved value, as `main` saves them"
)]
pub(crate) struct Password {
    pub(crate) digits: bool,
    pub(crate) length: f64,
    pub(crate) lowercase: bool,
    pub(crate) symbols: bool,
    pub(crate) uppercase: bool,
    pub(crate) count: f64,
}

impl Default for Password {
    fn default() -> Self {
        Self {
            digits: true,
            length: 16.0,
            lowercase: true,
            symbols: true,
            uppercase: true,
            count: 1.0,
        }
    }
}

impl Password {
    /// The character sets turned on, in the order `main` lists them.
    pub(crate) fn sets(&self) -> Vec<Set> {
        let wanted = [
            (self.uppercase, Set::Uppercase),
            (self.lowercase, Set::Lowercase),
            (self.digits, Set::Digits),
            (self.symbols, Set::Symbols),
        ];
        wanted
            .into_iter()
            .filter_map(|(on, set)| on.then_some(set))
            .collect()
    }

    fn on(&self) -> usize {
        TOGGLES.iter().filter(|toggle| (toggle.get)(self)).count()
    }
}

/// A character set's button, and how it reads and writes the option.
pub(crate) struct Toggle {
    pub(crate) label: &'static str,
    get: fn(&Password) -> bool,
    set: fn(&mut Password, bool),
}

/// The character set buttons, in the order `main` lists them.
pub(crate) static TOGGLES: [Toggle; 4] = [
    Toggle {
        label: "ABC",
        get: |options| options.uppercase,
        set: |options, on| options.uppercase = on,
    },
    Toggle {
        label: "abc",
        get: |options| options.lowercase,
        set: |options, on| options.lowercase = on,
    },
    Toggle {
        label: "123",
        get: |options| options.digits,
        set: |options, on| options.digits = on,
    },
    Toggle {
        label: "!@#",
        get: |options| options.symbols,
        set: |options, on| options.symbols = on,
    },
];

/// `Number(text)`, which the slider's number box hands over as text: an empty
/// box is 0, and `-` alone is not a number, so it changes nothing.
pub(crate) fn number(text: &str) -> Option<f64> {
    let text = text.trim();
    if text.is_empty() {
        return Some(0.0);
    }
    text.parse().ok().filter(|number: &f64| number.is_finite())
}

/// The options with the toggle flipped. The last set on cannot be turned off,
/// so there are none then.
pub(crate) fn flipped(options: &Password, toggle: &Toggle) -> Option<Password> {
    let on = (toggle.get)(options);
    if on && options.on() <= 1 {
        return None;
    }
    let mut next = options.clone();
    (toggle.set)(&mut next, !on);
    Some(next)
}

/// Length and Count, then a button for each character set.
pub(crate) fn draw(options: &Password, set: Callback<Password>) -> Element {
    let (for_length, for_count) = (options.clone(), options.clone());
    rsx! {
        Slider {
            label: "Length",
            min: f64::from(LENGTH.0),
            max: f64::from(LENGTH.1),
            value: options.length.to_string(),
            on_change: move |text: String| {
                if let Some(length) = number(&text) {
                    set.call(Password {
                        length,
                        ..for_length.clone()
                    });
                }
            },
        }
        Slider {
            label: "Count",
            min: f64::from(COUNT.0),
            max: f64::from(COUNT.1),
            value: options.count.to_string(),
            on_change: move |text: String| {
                if let Some(count) = number(&text) {
                    set.call(Password {
                        count,
                        ..for_count.clone()
                    });
                }
            },
        }
        div { class: "grid grid-cols-4 gap-2",
            for toggle in &TOGGLES {
                ToggleButton {
                    key: "{toggle.label}",
                    aria_label: format!("Toggle {}", toggle.label),
                    pressed: (toggle.get)(options),
                    on_click: {
                        let current = options.clone();
                        move |()| {
                            if let Some(next) = flipped(&current, toggle) {
                                set.call(next);
                            }
                        }
                    },
                    "{toggle.label}"
                }
            }
        }
    }
}
