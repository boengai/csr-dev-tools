//! The button that generates again, `main`'s `ModEnterAction` around a primary
//! `Button`: ⌘/Ctrl+Enter presses it while the Tool is open.

use std::rc::Rc;

use dioxus::prelude::*;
use platform::events::on_document_key_down;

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

/// The primary button under the options, and the key hint beside it. The key
/// is heard on the whole page for as long as this is mounted, which is as long
/// as the dialog's body is, and it is not left to a focused button to click as
/// well.
#[component]
pub(super) fn GenerateAction(label: &'static str, on_generate: Callback<()>) -> Element {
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
    let hint = use_hook(key_hint);
    rsx! {
        div { class: "flex items-center gap-3",
            div { class: "grow",
                Button {
                    block: true,
                    variant: ButtonVariant::Primary,
                    on_click: move |()| on_generate.call(()),
                    "{label}"
                }
            }
            kbd { class: "shrink-0 font-mono text-body-xs text-gray-500", "{hint}" }
        }
    }
}
