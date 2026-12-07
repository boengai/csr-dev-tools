//! `main`'s compact `TextInput`, which commits on Enter and on leaving, and
//! gives up on Escape. `ui`'s text field does not say either key.

use dioxus::prelude::*;

#[component]
pub(crate) fn Field(
    name: String,
    /// The input's accessible name.
    label: String,
    value: String,
    on_input: EventHandler<String>,
    /// Takes the focus when it appears.
    #[props(default)]
    focused: bool,
    on_commit: Option<EventHandler<()>>,
    on_cancel: Option<EventHandler<()>>,
) -> Element {
    let commit = move || {
        if let Some(on_commit) = on_commit {
            on_commit.call(());
        }
    };
    rsx! {
        div { class: "flex cursor-pointer items-center justify-between gap-2 rounded-sm border border-gray-700 bg-gray-950 px-2 py-1 text-body-xs text-gray-200 transition-colors focus-within:border-primary focus-within:shadow-[0_0_0_2px_oklch(0.55_0.22_310/0.15)]",
            input {
                class: "w-full grow select-text",
                r#type: "text",
                name,
                "aria-label": label,
                autocomplete: "off",
                spellcheck: "false",
                placeholder: "Type here...",
                value,
                onmounted: move |event| async move {
                    if focused && let Err(error) = event.set_focus(true).await {
                        dioxus::logger::tracing::warn!("{error}");
                    }
                },
                oninput: move |event| on_input.call(event.value()),
                onblur: move |_| commit(),
                onkeydown: move |event| match event.key() {
                    Key::Enter => commit(),
                    Key::Escape => {
                        if let Some(on_cancel) = on_cancel {
                            on_cancel.call(());
                        }
                    }
                    _ => {}
                },
            }
        }
    }
}
