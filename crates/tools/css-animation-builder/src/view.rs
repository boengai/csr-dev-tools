//! What the Tool draws, in the order `main` lays it out: the keyframes and the
//! settings on the left, the preview and the CSS on the right.

use dioxus::prelude::*;
use logic_css_animation::Animation;
use ui::components::css_output_cell::CssOutputCell;

use crate::keyframes::Keyframes;
use crate::preview::Preview;
use crate::settings::Settings;

/// What the visitor does, told to the owner, who gives back a new state. A
/// keyframe is named by its place.
#[derive(Clone, PartialEq)]
pub(crate) struct Handlers {
    pub(crate) duration: EventHandler<String>,
    pub(crate) timing: EventHandler<String>,
    pub(crate) iterations: EventHandler<String>,
    pub(crate) direction: EventHandler<String>,
    pub(crate) fill: EventHandler<String>,
    pub(crate) step: EventHandler<(usize, logic_css_animation::Field, String)>,
    pub(crate) color: EventHandler<(usize, String)>,
    pub(crate) add: EventHandler<u8>,
    pub(crate) remove: EventHandler<usize>,
    pub(crate) pause: EventHandler<()>,
    pub(crate) restart: EventHandler<()>,
}

/// The whole Tool for a state.
#[component]
pub(crate) fn Screen(animation: Animation, handlers: Handlers) -> Element {
    rsx! {
        div { class: "flex w-full grow flex-col gap-4 tablet:min-h-0 tablet:flex-row",
            div { class: "flex shrink-0 flex-col gap-4 overflow-auto tablet:w-1/2",
                Keyframes { animation: animation.clone(), handlers: handlers.clone() }
                div { class: "border-t-2 border-dashed border-gray-900" }
                Settings { animation: animation.clone(), handlers: handlers.clone() }
            }
            div { class: "flex flex-col gap-4 tablet:w-1/2",
                Preview {
                    frames: animation.preview_frames(),
                    animation: animation.preview_animation(),
                    play_state: animation.play_state(),
                    color: animation.preview_color().to_owned(),
                    restarts: animation.restarts(),
                    playing: animation.is_playing(),
                    on_pause: handlers.pause,
                    on_restart: handlers.restart,
                }
                CssOutputCell {
                    copy_label: "CSS animation",
                    value: animation.css(),
                    scrollable: true,
                }
            }
        }
    }
}

#[cfg(test)]
mod tests;
