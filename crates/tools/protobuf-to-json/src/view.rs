//! What the Tool draws, in the order `main` lays it out: the editor, the status,
//! then the prompt to load the example or, once there is a schema, the browser.

use std::rc::Rc;
use std::time::Duration;

use dioxus::prelude::*;
use logic_parsers::Detail;
use platform::timers::Timeout;
use registry::StorageKey;
use ui::components::button::{Button, ButtonSize};
use ui::components::code_field::CodeField;
use ui::components::copy_button::CopyButton;
use ui::components::schema_browser::{Badge, BadgeTone, Entry as Row, SchemaBrowser};
use ui::components::tool_status::ToolStatus;
use ui::primitives::toast;
use ui::saved_text::use_saved_text;

use crate::example::EXAMPLE_PROTO;
use crate::reading::{Picked, Reading, Schema, pick, read};

/// How long the visitor must pause before a typed source is read, as on `main`'s
/// `useToolInput`.
const PAUSE: Duration = Duration::from_millis(300);

/// The Tool's state, which lives as long as the body is shown. A typed source is
/// read after the pause, with the timer held here: typing again replaces it, so
/// only the last of a burst of keystrokes is read. A blank one clears the page at
/// once, and the example is read at once. The source saved is read on the first
/// render, so a restored page has no flash of the empty prompt.
#[component]
pub(crate) fn Body() -> Element {
    let mut text = use_saved_text(StorageKey::PROTOBUF_TO_JSON);
    let mut reading = use_signal(|| read(&text.get()));
    let mut waiting = use_signal(|| None::<Timeout>);
    let mut chosen = use_signal(|| None::<String>);
    let mut fault = use_signal(|| None::<String>);
    let picked = use_memo(move || pick(&reading(), chosen().as_deref()));
    // A sample that cannot be made is told once, and leaves the entry picked.
    use_effect(move || {
        if matches!(picked(), Some(Picked { detail: Err(_), .. })) {
            toast::error("Failed to generate JSON");
        }
    });
    let mut read_later = move |source: String| {
        waiting.set(None);
        if logic_parsers::is_blank(&source) {
            reading.set(Reading::Blank);
            return;
        }
        let at_once = source.clone();
        let timer = Timeout::start(PAUSE, move || reading.set(read(&source)));
        match timer {
            Ok(timeout) => waiting.set(Some(timeout)),
            // The host has no timers, so it reads at once.
            Err(_) => reading.set(read(&at_once)),
        }
    };
    rsx! {
        Screen {
            source: text.get(),
            reading: reading(),
            picked: picked(),
            fault: fault(),
            on_input: move |source: String| {
                text.typed(source.clone());
                read_later(source);
            },
            on_example: move |()| {
                waiting.set(None);
                text.set(EXAMPLE_PROTO.to_owned());
                reading.set(read(EXAMPLE_PROTO));
            },
            on_fault: move |message: String| fault.set(Some(message)),
            on_choose: move |full_name: String| chosen.set(Some(full_name)),
        }
    }
}

/// The whole Tool for a state. What the visitor does is told to the handlers,
/// and the owner gives back a new state.
#[component]
pub(crate) fn Screen(
    source: String,
    reading: Reading,
    picked: Option<Picked>,
    fault: Option<String>,
    on_input: EventHandler<String>,
    on_example: EventHandler<()>,
    on_fault: EventHandler<String>,
    on_choose: EventHandler<String>,
) -> Element {
    let error = fault.or_else(|| reading.error().map(str::to_owned));
    rsx! {
        div { class: "flex w-full grow flex-col gap-4",
            // `main`'s `CodeInput` has an `aria-label` and no label drawn: the label
            // stays, for assistive technology, and is hidden around the field.
            div { class: "flex min-h-0 w-full grow flex-col [&_label]:sr-only",
                CodeField {
                    label: "Proto definition input",
                    name: "proto-input",
                    placeholder: "Paste your .proto definition here...",
                    value: source,
                    on_input,
                    on_fault,
                }
            }
            ToolStatus { error: error.clone() }
            match reading {
                Reading::Understood(schema) => rsx! {
                    Browser { schema, picked, on_choose }
                },
                Reading::Blank if error.is_none() => rsx! {
                    Prompt { on_example }
                },
                _ => rsx! {},
            }
        }
    }
}

/// What a blank source says: paste one, or load the example.
#[component]
fn Prompt(on_example: EventHandler<()>) -> Element {
    rsx! {
        div { class: "flex flex-col items-center gap-3 py-8 text-center",
            p { class: "text-body-xs text-gray-500",
                "Paste a .proto definition to explore its message types and generate sample JSON"
            }
            Button {
                size: ButtonSize::Small,
                on_click: move |()| on_example.call(()),
                "Load Example"
            }
        }
    }
}

/// The badge of an entry's kind: its glyph, its colour, and the name it is read as.
fn badge(message: bool) -> Badge {
    let (glyph, label, tone) = if message {
        ("M", "Message type", BadgeTone::Blue)
    } else {
        ("E", "Enum type", BadgeTone::Green)
    };
    Badge {
        glyph,
        label: label.to_owned(),
        tone,
    }
}

/// The list of messages and enums, with the detail of the one picked beside it.
#[component]
fn Browser(schema: Schema, picked: Option<Picked>, on_choose: EventHandler<String>) -> Element {
    let rows = schema
        .entries()
        .iter()
        .map(|entry| {
            let badge = badge(entry.kind == logic_parsers::EntryKind::Message);
            Row {
                label: format!("{} - {}", entry.name, badge.label),
                badge,
                id: entry.full_name.clone(),
                name: entry.name.clone(),
            }
        })
        .collect();
    rsx! {
        SchemaBrowser {
            filter: rsx! {},
            entries: rows,
            selected: picked.as_ref().map(|entry| entry.id.clone()),
            empty: "No message types found",
            on_select: on_choose,
            detail: match picked {
                Some(Picked { name, detail: Ok(shown), .. }) => rsx! {
                    Sample { name, shown }
                },
                Some(Picked { detail: Err(reason), .. }) => rsx! {
                    p { class: "py-8 text-center text-body-xs text-error", "{reason}" }
                },
                None => rsx! {
                    p { class: "py-8 text-center text-body-xs text-gray-500",
                        "Select a message from the list to view its JSON structure"
                    }
                },
            },
        }
    }
}

/// The sample of the entry picked, and Copy for the JSON of it.
#[component]
fn Sample(name: String, shown: Rc<Detail>) -> Element {
    rsx! {
        div { class: "flex flex-col gap-2",
            div { class: "flex items-center justify-between",
                h3 { class: "text-body-sm font-semibold text-gray-100", "{name}" }
                CopyButton { label: "Copy JSON", value: shown.copy.clone() }
            }
            pre { class: "overflow-x-auto rounded border border-gray-800 bg-gray-950 p-4 font-mono text-body-xs text-gray-200",
                "{shown.display}"
            }
        }
    }
}

#[cfg(test)]
mod tests;
