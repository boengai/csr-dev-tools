//! What the Tool draws, in the order `main` lays it out: the colour picker,
//! the status, and a box for each format beside its swatch. Whatever a visitor
//! typed is a text node or an attribute value, so it is never read as markup;
//! a swatch's colour is set as a style property (ADR-0034 §11), which the
//! browser parses as a colour and ignores when it is not one.

use dioxus::prelude::*;
use logic_color_converter::{Converter, Format};
use ui::components::color_input::{ColorInput, ColorInputSize};
use ui::components::copy_button::CopyButton;
use ui::components::noto_emoji::{Emoji, NotoEmoji};
use ui::components::text_field::TextField;
use ui::components::tool_status::ToolStatus;

/// The whole Tool for a state. What the visitor does is told to the handlers,
/// and the owner gives back a new state.
#[component]
pub(crate) fn Screen(
    state: Converter,
    on_type: EventHandler<(Format, String)>,
    on_pick: EventHandler<String>,
) -> Element {
    rsx! {
        div { class: "flex size-full grow flex-col gap-2",
            // `<input type="color">` takes only `#rrggbb`: anything else, a
            // half-typed hex, makes the browser warn, so it shows black.
            ColorInput {
                aria_label: "Color picker",
                size: ColorInputSize::Full,
                value: state.picker_value().to_owned(),
                on_input: on_pick,
            }
            ToolStatus { error: state.error().map(str::to_owned) }
            div { class: "flex flex-wrap gap-4", "aria-live": "polite",
                for format in Format::ALL {
                    Row {
                        key: "{format.key()}",
                        format,
                        value: state.fields().get(format).to_owned(),
                        on_type,
                    }
                }
            }
        }
    }
}

/// A format's box, with its swatch before it and a copy button inside it. The
/// swatch is the box's text as a colour, and a thinking face while it is
/// empty. A new colour is a new swatch, which fades in.
#[component]
fn Row(format: Format, value: String, on_type: EventHandler<(Format, String)>) -> Element {
    let label = format.label();
    rsx! {
        div { class: "flex w-full items-end gap-2",
            if value.is_empty() {
                NotoEmoji { emoji: Emoji::ThinkingFace, size: 40 }
            } else {
                div {
                    key: "{value}",
                    class: "mb-1 size-10 shrink-0 rounded shadow transition-[opacity,scale] duration-300 ease-out starting:scale-80 starting:opacity-0",
                    background_color: "{value}",
                }
            }
            TextField {
                label,
                name: format.key(),
                placeholder: format.placeholder(),
                value: value.clone(),
                on_input: move |text| on_type.call((format, text)),
                suffix: rsx! {
                    CopyButton { label, value }
                },
            }
        }
    }
}

#[cfg(test)]
mod tests;
