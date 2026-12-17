//! The preview: a square that wears the animation, with the buttons that pause
//! it and start it over. Its keyframes are a constructed stylesheet; the
//! `animation` it runs and the rest of its style are style properties.

use dioxus::logger::tracing::warn;
use dioxus::prelude::*;
use logic_css_animation::{Frame as Keyframe, PREVIEW_NAME};
use platform::stylesheet::{Declaration, Frame, Invalid, Keyframes, Stylesheet};

/// The preview for a state. The square is drawn afresh each time `restarts`
/// changes, which starts its animation again, as `main` does with a `key`.
#[component]
pub(crate) fn Preview(
    frames: Vec<Keyframe>,
    animation: String,
    play_state: &'static str,
    color: String,
    restarts: u32,
    playing: bool,
    on_pause: EventHandler<()>,
    on_restart: EventHandler<()>,
) -> Element {
    // Adopted once, and given back when the body is dropped.
    let sheet = use_hook(|| Stylesheet::adopt().ok());
    use_effect(use_reactive!(|frames| {
        if let Some(sheet) = &sheet
            && let Err(error) = write_keyframes(sheet, &frames)
        {
            warn!("the preview's keyframes were not written: {error}");
        }
    }));
    let pause_label = if playing {
        "\u{275a}\u{275a} Pause"
    } else {
        "\u{25b6} Play"
    };
    rsx! {
        div { class: "flex flex-col gap-2",
            div { class: "flex items-center justify-between",
                h3 { class: "text-body-sm font-medium text-gray-300", "Preview" }
                div { class: "flex gap-2",
                    ChipButton { label: pause_label, on_click: on_pause }
                    ChipButton { label: "\u{21bb} Restart", on_click: on_restart }
                }
            }
            div { class: "flex items-center justify-center rounded-lg border border-gray-800 bg-gray-950 p-12",
                for restart in std::iter::once(restarts) {
                    div {
                        key: "{restart}",
                        class: "csr-anim-target h-20 w-20 rounded-lg",
                        background_color: color.as_str(),
                        animation: animation.as_str(),
                        animation_play_state: play_state,
                    }
                }
            }
        }
    }
}

/// A small button of the pair above the preview.
#[component]
fn ChipButton(label: &'static str, on_click: EventHandler<()>) -> Element {
    rsx! {
        button {
            class: "rounded border border-gray-700 px-2 py-1 text-body-xs text-gray-400 hover:border-primary hover:text-primary",
            r#type: "button",
            onclick: move |_| on_click.call(()),
            "{label}"
        }
    }
}

/// Puts the frames in the sheet as the preview's `@keyframes` rule.
fn write_keyframes(sheet: &Stylesheet, frames: &[Keyframe]) -> Result<(), String> {
    let rule = keyframes(frames).map_err(|refused| refused.to_string())?;
    sheet
        .set_keyframes(&[rule])
        .map_err(|failed| failed.to_string())
}

/// The preview's `@keyframes` rule for `frames`. Each value is a declaration
/// the browser parses as a value, never part of rule text
/// (`platform::stylesheet`), and one that carries a brace or a semicolon is
/// refused, so a colour that is not a colour leaves the sheet as it was.
pub(crate) fn keyframes(frames: &[Keyframe]) -> Result<Keyframes, Invalid> {
    let frames = frames
        .iter()
        .map(|frame| {
            Frame::new(
                f64::from(frame.percent),
                vec![
                    Declaration::new("opacity", &frame.opacity)?,
                    Declaration::new("transform", &frame.transform)?,
                    Declaration::new("background-color", &frame.background_color)?,
                ],
            )
        })
        .collect::<Result<Vec<_>, _>>()?;
    Keyframes::new(PREVIEW_NAME, frames)
}
