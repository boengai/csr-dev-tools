//! [`ProgressBar`], `main`'s `ProgressBar.tsx`: how far a run of known length
//! has got.

use dioxus::prelude::*;

/// A bar filled to `value` percent, clamped to 0 to 100. The fill follows a
/// change over half a second, where `main`'s spring settles in about as long.
#[component]
pub fn ProgressBar(value: f64) -> Element {
    // Not a number is empty, and the browser takes no fraction of a percent
    // beyond what the screen shows.
    let percent = if value.is_nan() {
        0.0
    } else {
        value.clamp(0.0, 100.0)
    };
    rsx! {
        div { class: "flex w-full shrink-0 flex-col gap-2",
            div {
                class: "h-2 w-full rounded-full bg-gray-300",
                role: "progressbar",
                "aria-valuemax": "100",
                "aria-valuemin": "0",
                "aria-valuenow": "{percent.round()}",
                div {
                    class: "h-full rounded-full bg-primary transition-[width] duration-500 ease-out",
                    width: "{percent}%",
                }
            }
        }
    }
}

#[cfg(test)]
mod tests;
