//! The Hash tab: a password and a cost, and the hash they make with its
//! breakdown. Its state is the tab's, so it starts again when the tab is
//! picked again, as `main`'s does.

use dioxus::prelude::*;
use ui::components::copy_button::CopyButton;
use ui::components::tool_status::ToolStatus;
use ui::primitives::select::Select;
use ui::primitives::toast;

use crate::elapsed::use_elapsed;
use crate::hashing::{DEFAULT_COST, HASH_FAILED, breakdown, cost_options, notices};
use crate::job::use_job;
use crate::parts::{PasswordField, RunRow, Running, hundredths};
use crate::worker::{Hashed, hash};

#[component]
pub(crate) fn HashTab(processing: Signal<bool>) -> Element {
    let mut password = use_signal(String::new);
    let cost = use_signal(|| DEFAULT_COST.to_string());
    let job = use_job::<Hashed>();
    let elapsed = use_elapsed(job.pending);
    use_effect(move || processing.set((job.pending)()));

    let run = move |()| {
        if *job.pending.peek() {
            return;
        }
        let rounds = cost.peek().parse().unwrap_or(DEFAULT_COST);
        job.start(hash(password.peek().clone(), rounds), || {
            toast::error(HASH_FAILED);
        });
    };
    let running = (job.pending)();
    let rounds = cost().parse().unwrap_or(DEFAULT_COST);
    rsx! {
        div { class: "flex w-full flex-col gap-4",
            PasswordField {
                aria_label: "Password to hash",
                name: "hash-password",
                placeholder: "Enter password to hash...",
                value: password(),
                disabled: running,
                on_input: move |text| {
                    password.set(text);
                    job.reset();
                },
                on_enter: run,
            }
            Select {
                aria_label: "Cost factor",
                placeholder: "Cost factor",
                options: cost_options(),
                value: Some(cost()),
                disabled: running,
                on_change: move |value| job.change(cost, value),
            }
            RunRow {
                label: "Hash Password",
                busy_label: "Hashing...",
                running,
                on_run: run,
            }
            if running {
                Running { busy_label: "Hashing...", seconds: elapsed() }
            }
            ToolStatus { error: None, notices: notices(&password(), rounds) }
            div { "aria-live": "polite", class: "flex flex-col gap-3",
                if let Some(done) = job.result.read().as_ref().filter(|_| !running) {
                    Hash { done: done.clone() }
                }
            }
        }
    }
}

/// The hash with its Copy button, the parts `main` shows below it, and how
/// long it took.
#[component]
pub(crate) fn Hash(done: Hashed) -> Element {
    let parts = breakdown(&done.hash);
    let took = hundredths(done.elapsed.as_secs_f64());
    rsx! {
        div { class: "flex items-center justify-between gap-2 rounded border border-gray-800 bg-gray-950 px-3 py-2",
            span { class: "min-w-0 font-mono text-body-xs break-all text-gray-200", "{done.hash}" }
            CopyButton { label: "hash", value: done.hash.clone() }
        }
        if let Some(parts) = parts {
            div { class: "flex flex-wrap gap-3 text-body-xs text-gray-400",
                span {
                    "Version: "
                    span { class: "font-mono text-gray-300", "{parts.version}" }
                }
                span {
                    "Rounds: "
                    span { class: "font-mono text-gray-300", "{parts.rounds}" }
                }
                span {
                    "Salt: "
                    span { class: "font-mono text-gray-300", "{parts.salt}" }
                }
            }
        }
        p { class: "text-body-xs text-gray-500", "Generated in {took}s" }
    }
}
