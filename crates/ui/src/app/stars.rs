//! The stars behind the page, `main`'s `TwinkleStarsAnimate.tsx`. The
//! `twinkle` keyframes are `src/index.css`'s.

use dioxus::prelude::*;

use super::settings::use_settings;

/// The most stars a field holds, and the numbers each one is drawn from.
const MOST: usize = 31;
const PARTS: usize = 5;
pub(super) const BYTES: usize = (1 + MOST * PARTS) * 4;

#[derive(Debug, PartialEq)]
pub(super) struct Star {
    /// Seconds before it first twinkles, and for each twinkle.
    pub(super) delay: f64,
    pub(super) duration: f64,
    /// Across, in pixels.
    pub(super) size: f64,
    /// Where it stands, in percent of the field.
    pub(super) x: f64,
    pub(super) y: f64,
}

/// Twelve to thirty-one stars from random bytes: one byte for how many, then
/// four to each number of each star.
pub(super) fn scattered(random: &[u8; BYTES]) -> Vec<Star> {
    let count = usize::from(random[0] % 20) + 12;
    let (numbers, _) = random[4..].as_chunks::<4>();
    let mut numbers = numbers
        .iter()
        // Each in [0, 1), as `Math.random` is.
        .map(|&bytes| f64::from(u32::from_le_bytes(bytes)) / (f64::from(u32::MAX) + 1.0));
    let mut next = move || numbers.next().unwrap_or_default();
    (0..count)
        .map(|_| Star {
            delay: next() * 2.0,
            duration: next() * 2.0 + 1.0,
            size: next() * 3.0 + 1.0,
            x: next() * 100.0,
            y: next() * 90.0,
        })
        .collect()
}

/// Nothing while the setting is off.
#[component]
pub(super) fn Stars() -> Element {
    if !use_settings().may_animate() {
        return rsx! {};
    }
    rsx! {
        Field {}
    }
}

/// New stars each time it is mounted, which stay while it is.
#[component]
fn Field() -> Element {
    let stars = use_hook(|| {
        let mut random = [0; BYTES];
        // A page with no `crypto` gets its stars all in one place.
        platform::random::fill(&mut random).ok();
        std::rc::Rc::new(scattered(&random))
    });
    rsx! {
        section { class: "fixed top-0 left-0 z-0 h-[90dvh] w-full overflow-hidden",
            for (place, star) in stars.iter().enumerate() {
                div {
                    key: "{place}",
                    class: "absolute rounded-full bg-white",
                    animation: "twinkle {star.duration}s ease-in-out {star.delay}s infinite",
                    height: "{star.size}px",
                    left: "{star.x}%",
                    top: "{star.y}%",
                    width: "{star.size}px",
                }
            }
        }
    }
}
