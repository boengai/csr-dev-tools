//! [`CopyButton`], `main`'s `CopyButton.tsx` in its icon-only look.

use std::time::Duration;

use dioxus::core::spawn_forever;
use dioxus::logger::tracing::warn;
use dioxus::prelude::*;
use platform::timers::Timeout;

use crate::components::icons::{CheckIcon, CopyIcon};
use crate::primitives::toast;

/// How long the check shows after a copy.
const COPIED_FOR: Duration = Duration::from_secs(2);

/// Copies `value` and toasts whether the clipboard took it, for a press that
/// is not a [`CopyButton`]'s (a swatch is its own Copy).
///
/// The browser writes whether or not the button is still there, so the toast
/// must say how it went even after its Tool has closed, as the awaited promise
/// does on `main`: the task outlives the button.
pub(crate) fn copy_text(value: &str) {
    let write = platform::clipboard::write_text(value);
    spawn_forever(async move {
        match write.await {
            Ok(()) => toast::success("Copied to clipboard"),
            Err(error) => {
                warn!("the clipboard refused a copy: {error}");
                toast::error("Failed to copy to clipboard");
            }
        }
    });
}

/// Copies `value`, and toasts whether the clipboard took it. It is named
/// "Copy `label` to clipboard", and disabled, so it cannot be pressed, while
/// `value` is empty.
///
/// The check replaces the copy icon for two seconds after a press, whatever
/// the clipboard said, as on `main`. The icons are stacked and cross-fade:
/// the leaving one fades out, then the other fades in (ADR-0034 §6).
#[component]
pub fn CopyButton(label: String, value: String) -> Element {
    let mut copied = use_signal(|| false);
    let mut showing = use_signal(|| None::<Timeout>);
    let done = use_callback(move |()| copied.set(false));
    let empty = value.is_empty();
    let copy = move |_| {
        copy_text(&value);
        copied.set(true);
        // Replacing the timer cancels the one before it.
        showing.set(Timeout::start(COPIED_FOR, move || done.call(())).ok());
    };
    rsx! {
        button {
            class: "group relative inline-flex size-8 shrink-0 cursor-pointer items-center justify-center rounded-md p-1.5 text-body-sm transition-colors hover:bg-gray-800 focus-visible:ring-2 focus-visible:ring-offset-2 focus-visible:outline-none disabled:pointer-events-none disabled:opacity-50",
            r#type: "button",
            "aria-label": "Copy {label} to clipboard",
            "data-copied": if copied() { "" },
            disabled: empty,
            onclick: copy,
            span { class: "inline-flex transition-[opacity,scale] delay-150 duration-150 group-data-copied:scale-80 group-data-copied:opacity-0 group-data-copied:delay-0",
                CopyIcon {}
            }
            span { class: "absolute inset-0 inline-flex scale-80 items-center justify-center text-success opacity-0 transition-[opacity,scale] duration-150 group-data-copied:scale-100 group-data-copied:opacity-100 group-data-copied:delay-150",
                CheckIcon {}
            }
        }
    }
}
