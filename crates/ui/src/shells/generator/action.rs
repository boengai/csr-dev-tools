//! The button that generates again, `main`'s `ModEnterAction` around a primary
//! `Button`: ⌘/Ctrl+Enter presses it while the Tool is open. A slow Tool's
//! (`SlowAction`) is disabled while a run is awaited, and says so.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use dioxus::prelude::*;
use platform::events::on_document_key_down;
use platform::timers::Timeout;

use crate::components::button::{Button, ButtonVariant};

/// Whether the user agent is an Apple platform's, as `main`'s `MOD_KEY_LABEL`
/// tests it.
pub(super) fn is_apple(agent: &str) -> bool {
    let agent = agent.to_lowercase();
    ["mac", "iphone", "ipad"]
        .iter()
        .any(|name| agent.contains(name))
}

/// The hint beside the button: `⌘↵` on an Apple platform and `Ctrl+↵`
/// elsewhere, as `main`'s `MOD_KEY_LABEL` has it.
pub(super) fn key_hint() -> &'static str {
    let apple = platform::navigator::user_agent().is_ok_and(|agent| is_apple(&agent));
    if apple { "⌘↵" } else { "Ctrl+↵" }
}

/// Whether `key` is Enter with Ctrl or Meta held.
pub(super) fn is_mod_enter(key: &platform::events::KeyDown) -> bool {
    key.key() == "Enter" && (key.ctrl() || key.meta())
}

/// Calls `on_generate` on ⌘/Ctrl+Enter. The key is heard on the whole page for
/// as long as the caller is mounted, which is as long as the dialog's body is,
/// and it is not left to a focused button to click as well.
pub(in crate::shells) fn use_mod_enter(on_generate: Callback<()>) {
    // Dropped with the component, which removes the listener.
    use_hook(|| {
        Rc::new(
            on_document_key_down(move |key| {
                if is_mod_enter(key) {
                    key.prevent_default();
                    on_generate.call(());
                }
            })
            .ok(),
        )
    });
}

/// The `button` and the key hint beside it.
pub(in crate::shells) fn action_row(button: Element) -> Element {
    let hint = use_hook(key_hint);
    rsx! {
        div { class: "flex items-center gap-3",
            div { class: "grow", {button} }
            kbd { class: "shrink-0 font-mono text-body-xs text-gray-500", "{hint}" }
        }
    }
}

/// The primary button under the options, and the key hint beside it.
#[component]
pub(super) fn GenerateAction(label: &'static str, on_generate: Callback<()>) -> Element {
    use_mod_enter(on_generate);
    action_row(rsx! {
        Button {
            block: true,
            variant: ButtonVariant::Primary,
            on_click: move |()| on_generate.call(()),
            "{label}"
        }
    })
}

/// A primary button, with an icon and a label, and the key hint beside it:
/// `main`'s `ModEnterAction` around a `Button`. The shell's `on_trigger` holds
/// what a press does while the button is disabled, which is nothing, since the
/// key is heard as long as the button is mounted.
#[component]
pub(in crate::shells) fn ModEnterAction(
    label: String,
    disabled: bool,
    icon: Option<Element>,
    on_trigger: Callback<()>,
) -> Element {
    use_mod_enter(on_trigger);
    action_row(rsx! {
        Button {
            block: true,
            disabled,
            icon,
            variant: ButtonVariant::Primary,
            on_click: move |()| on_trigger.call(()),
            "{label}"
        }
    })
}

/// [`GenerateAction`] for a slow run: while one is awaited the button is
/// disabled and shows a spinner with the time it has taken, and the key does
/// nothing (`main`'s `busy`): the shell's `on_generate` ignores a press while a
/// run is awaited.
#[component]
pub(super) fn SlowAction(label: &'static str, busy: bool, on_generate: Callback<()>) -> Element {
    use_mod_enter(on_generate);
    action_row(rsx! {
        Button {
            block: true,
            disabled: busy,
            variant: ButtonVariant::Primary,
            on_click: move |()| on_generate.call(()),
            if busy {
                Generating {}
            } else {
                "{label}"
            }
        }
    })
}

/// How often the time on the button is read again.
const TICK: Duration = Duration::from_millis(100);

/// The seconds a run has taken, to a tenth, as `main`'s `elapsed.toFixed(1)`.
pub(super) fn seconds(elapsed: Duration) -> String {
    format!("{:.1}", elapsed.as_secs_f64())
}

/// A spinner, and the time since this was drawn: it is drawn when a run starts
/// and goes when it ends. The spinner is CSS, so no timer moves it.
#[component]
fn Generating() -> Element {
    let started = use_hook(|| platform::clock::now().ok());
    let mut ticks = use_signal(|| 0_u32);
    let timer = use_hook(|| Rc::new(RefCell::new(None::<Timeout>)));
    // Each tick asks for the next. Dropped with the component, which cancels
    // the one asked for.
    use_effect(move || {
        ticks();
        *timer.borrow_mut() = Timeout::start(TICK, move || ticks += 1).ok();
    });
    // Reading it here is what draws the time again on each tick.
    ticks();
    let elapsed = started
        .zip(platform::clock::now().ok())
        .map_or(Duration::ZERO, |(from, now)| now.saturating_sub(from));
    rsx! {
        span { class: "flex items-center gap-2",
            span {
                class: "inline-block size-4 animate-spin rounded-full border-2 border-white/30 border-t-white",
                "aria-hidden": "true",
            }
            "Generating… {seconds(elapsed)}s"
        }
    }
}
