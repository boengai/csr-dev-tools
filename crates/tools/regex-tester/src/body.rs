//! The open dialog: its state, the pause before a run, and the run.

use dioxus::prelude::*;
use platform::timers::Timeout;

use crate::run::{self, Engine};
use crate::session::{self, Edit, PAUSE, Session};
use crate::view::Screen;

/// The frame shows the body only while the Tool is open, so closing it drops
/// the body and all it holds. A run still going is stopped with it: its worker
/// is terminated, or a runaway pattern would go on after the visitor has left.
#[component]
pub(crate) fn Body() -> Element {
    let mut session = use_signal(Session::default);
    // Replacing the timer cancels the one before it.
    let mut wait = use_signal(|| None::<Timeout>);
    // The editor could not be drawn.
    let mut fault = use_signal(|| None::<String>);
    let fire = use_callback(move |ticket: u64| {
        let Some(running) = session::start(&session.peek(), &run::engine(), ticket) else {
            return;
        };
        spawn(async move {
            let reading = running.await;
            if session.peek().is_latest(ticket) {
                session.write().finish(ticket, reading);
            }
        });
    });
    let edit = use_callback(move |edit: Edit| {
        wait.set(None);
        let ticket = session::edited(&mut session.write(), &run::engine(), edit);
        if let Some(ticket) = ticket {
            wait.set(Timeout::start(PAUSE, move || fire.call(ticket)).ok());
        }
    });
    // Not `supersede`: the task that waits may be dropped first, and the bridge
    // then says nothing is pending while its worker still runs.
    use_drop(move || Engine::cancel(&run::engine()));
    let state = session.read();
    rsx! {
        Screen {
            pattern: state.pattern.clone(),
            flags: state.flags,
            text: state.text.clone(),
            error: fault().or_else(|| state.error.clone()),
            pending: state.pending,
            found: state.found.clone(),
            limit: state.limit,
            on_edit: edit,
            on_more: move |()| session.write().show_more(),
            on_fault: move |message| fault.set(Some(message)),
        }
    }
}
