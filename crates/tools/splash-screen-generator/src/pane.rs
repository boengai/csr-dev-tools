//! What the Tool draws in the input pane (`SplashScreenGenerator.tsx`'s
//! `SplashSourcePreview`): the image on the chosen background at the chosen
//! scale, as a maskable icon with its safe zone, a portrait screen and a
//! landscape one.

use dioxus::prelude::*;
use logic_splash_screen::safe_zone_border;
use ui::shells::file_processor::{Source, use_file_controls};

use crate::Controls;

/// What a source of under 512 pixels on a side is warned of.
pub(crate) const TOO_SMALL: &str = "Source is smaller than 512x512 — quality may suffer";

pub(crate) fn draw_source(source: &Source) -> Element {
    let url = source.preview_url().map(str::to_owned);
    let natural = (source.width(), source.height());
    rsx! {
        Preview { url, natural }
    }
}

/// One framed copy of the image, `scale` percent of its box.
fn picture(url: Option<&str>, alt: &str, scale: &str) -> Element {
    rsx! {
        if let Some(url) = url {
            img {
                class: "object-contain",
                alt,
                src: "{url}",
                height: "{scale}%",
                width: "{scale}%",
            }
        }
    }
}

/// The live preview of the controls on the source: drawn again as they change.
#[component]
fn Preview(url: Option<String>, natural: (u32, u32)) -> Element {
    let controls = use_file_controls::<Controls>().get();
    preview(&controls, url.as_deref(), natural)
}

/// The preview of `controls`: a maskable icon with its dashed safe zone, a
/// portrait screen and a landscape one, the source smaller than 512x512 warned of.
pub(crate) fn preview(controls: &Controls, url: Option<&str>, natural: (u32, u32)) -> Element {
    let (background, scale) = (&controls.background, &controls.image_scale);
    let border = safe_zone_border(background);
    let too_small = natural.0 < 512 || natural.1 < 512;
    rsx! {
        div { class: "flex grow flex-col items-center justify-center gap-3 p-4",
            div { class: "flex flex-row items-end gap-3",
                div { class: "flex flex-col items-center gap-1",
                    div {
                        class: "relative flex size-24 items-center justify-center overflow-hidden rounded border border-gray-800",
                        background_color: "{background}",
                        {picture(url, "maskable icon", scale)}
                        div { class: "pointer-events-none absolute inset-0 flex items-center justify-center",
                            div {
                                class: "rounded-full border-2 border-dashed",
                                border_color: "{border}",
                                height: "80%",
                                width: "80%",
                            }
                        }
                    }
                    span { class: "text-body-xs text-gray-500", "Icon" }
                }
                div { class: "flex flex-col items-center gap-1",
                    div {
                        class: "relative flex items-center justify-center overflow-hidden rounded border border-gray-800",
                        background_color: "{background}",
                        height: "128px",
                        width: "59px",
                        {picture(url, "portrait splash", scale)}
                    }
                    span { class: "text-body-xs text-gray-500", "Portrait" }
                }
                div { class: "flex flex-col items-center gap-1",
                    div {
                        class: "relative flex items-center justify-center overflow-hidden rounded border border-gray-800",
                        background_color: "{background}",
                        height: "59px",
                        width: "128px",
                        {picture(url, "landscape splash", scale)}
                    }
                    span { class: "text-body-xs text-gray-500", "Landscape" }
                }
            }
            span { class: "text-body-xs text-gray-500", "Dashed circle = maskable safe zone (80%)" }
            if too_small {
                span { class: "text-body-xs text-warning", "{TOO_SMALL}" }
            }
        }
    }
}
