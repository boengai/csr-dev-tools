//! The Verify tab: a password and a hash, and whether they match. A hash that
//! is no hash is said in the status slot and the worker is not asked. Its state
//! is the tab's, so it starts again when the tab is picked again, as `main`'s
//! does.

use dioxus::prelude::*;
use ui::components::code_field::CodeField;
use ui::components::tool_status::ToolStatus;
use ui::text::trim_js;

use crate::elapsed::use_elapsed;
use crate::hashing::{VERIFY_FAILED, check_hash};
use crate::job::use_job;
use crate::parts::{PasswordField, RunRow, Running, hundredths};
use crate::worker::{Verified, verify};

#[component]
pub(crate) fn VerifyTab(processing: Signal<bool>) -> Element {
    let mut password = use_signal(String::new);
    let mut hash = use_signal(String::new);
    let mut problem = use_signal(|| None::<String>);
    let mut fault = use_signal(|| None::<String>);
    let job = use_job::<Verified>();
    let elapsed = use_elapsed(job.pending);
    use_effect(move || processing.set((job.pending)()));

    let run = move |()| {
        if *job.pending.peek() {
            return;
        }
        let typed = trim_js(&hash.peek()).to_owned();
        if let Err(message) = check_hash(&typed) {
            job.reset();
            problem.set(Some(message));
            return;
        }
        problem.set(None);
        job.start(verify(password.peek().clone(), typed), move || {
            problem.set(Some(VERIFY_FAILED.to_owned()));
        });
    };
    let running = (job.pending)();
    rsx! {
        div { class: "flex w-full flex-col gap-4",
            PasswordField {
                aria_label: "Password to verify",
                name: "verify-password",
                placeholder: "Enter password...",
                value: password(),
                disabled: running,
                on_input: move |text| {
                    password.set(text);
                    problem.set(None);
                    job.reset();
                },
                on_enter: run,
            }
            // `main`'s `CodeInput` has an `aria-label` and draws no label, a
            // `minHeight` of 60px, and is `disabled` while a run goes (dimmed,
            // and not editable): `inert` does the last here.
            div {
                class: if running { "opacity-50 [&_.cm-editor]:min-h-[60px] [&_label]:sr-only" } else { "[&_.cm-editor]:min-h-[60px] [&_label]:sr-only" },
                inert: running.then_some(""),
                CodeField {
                    label: "Bcrypt hash to verify",
                    name: "verify-hash",
                    placeholder: "Enter bcrypt hash ($2b$...)",
                    value: hash(),
                    on_input: move |text| {
                        hash.set(text);
                        problem.set(None);
                        job.reset();
                    },
                    on_fault: move |message| fault.set(Some(message)),
                }
            }
            RunRow {
                label: "Verify Password",
                busy_label: "Verifying...",
                running,
                on_run: run,
            }
            if running {
                Running { busy_label: "Verifying...", seconds: elapsed() }
            }
            ToolStatus { error: fault().or(problem()) }
            div { "aria-live": "polite", class: "flex flex-col gap-3",
                if let Some(done) = *job.result.read() {
                    if !running {
                        Verdict { done }
                    }
                }
            }
        }
    }
}

/// Whether the password matches, and how long the check took.
#[component]
pub(crate) fn Verdict(done: Verified) -> Element {
    let took = hundredths(done.elapsed.as_secs_f64());
    rsx! {
        if done.matched {
            div { class: "inline-flex items-center gap-1.5 rounded border border-success/50 bg-success/10 px-2.5 py-1.5 text-body-xs font-medium text-success",
                span { "aria-hidden": "true", "✅" }
                span { "Password matches hash" }
            }
        } else {
            div { class: "inline-flex items-center gap-1.5 rounded border border-error/50 bg-error/10 px-2.5 py-1.5 text-body-xs font-medium text-error",
                span { "aria-hidden": "true", "❌" }
                span { "Password does not match" }
            }
        }
        p { class: "text-body-xs text-gray-500", "Verified in {took}s" }
    }
}
