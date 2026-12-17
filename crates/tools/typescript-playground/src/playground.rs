//! The Tool's body: the editors the bridge makes once the body is in the
//! page, and what the visitor sees of them (the diagnostics, the emitted
//! JavaScript, whether the editors are made yet).

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use bridges::monaco::{self, Options, Theme, Urls};
use dioxus::prelude::*;
use platform::bridges::{MONACO, MONACO_EDITOR_WORKER, MONACO_STYLESHEET, MONACO_TS_WORKER};
use platform::timers::Timeout;
use ui::primitives::toast;

use crate::diagnostics::{Diagnostic, kept};
use crate::emit::{Emitted, copyable, emitted, not_loaded};
use crate::sample::SAMPLE_CODE;
use crate::view::{JS_PARENT_ID, Screen, TS_PARENT_ID};

/// How long the document must rest before its JavaScript is asked for, as
/// `main`'s `useDebounceCallback(…, 500)`.
const PAUSE: Duration = Duration::from_millis(500);

/// The editors, once they are made. The body holds the only strong reference:
/// the bridge's callbacks hold the timer and signals below, never this, so
/// dropping the body takes the editors down.
type Editors = Rc<RefCell<Option<Rc<monaco::Playground>>>>;

/// Starts the pause that ends in a new `tick`, and takes the one before it
/// back: only the last change of a burst is emitted.
fn rest(pause: &RefCell<Option<Timeout>>, mut tick: Signal<u32>) {
    let started = Timeout::start(PAUSE, move || {
        if let Ok(mut tick) = tick.try_write() {
            *tick += 1;
        }
    });
    // The host has no timers, so nothing is asked for there.
    *pause.borrow_mut() = started.ok();
}

/// Makes the editors in the two elements, and tells the body what they report.
async fn open(
    editors: Editors,
    pause: Rc<RefCell<Option<Timeout>>>,
    tick: Signal<u32>,
    mut edits: Signal<u32>,
    mut diagnostics: Signal<Vec<Diagnostic>>,
    mut ready: Signal<bool>,
    mut fault: Signal<Option<String>>,
) {
    let (editor_worker, stylesheet, ts_worker) = (
        MONACO_EDITOR_WORKER.to_string(),
        MONACO_STYLESHEET.to_string(),
        MONACO_TS_WORKER.to_string(),
    );
    let urls = Urls {
        editor_worker: &editor_worker,
        stylesheet: &stylesheet,
        ts_worker: &ts_worker,
    };
    let options = Options {
        doc: SAMPLE_CODE,
        js_parent_id: JS_PARENT_ID,
        theme: Theme::Dark,
        ts_parent_id: TS_PARENT_ID,
    };
    let opened = monaco::mount(
        &MONACO.to_string(),
        &urls,
        &options,
        move || {
            if let Ok(mut edits) = edits.try_write() {
                *edits += 1;
            }
            rest(&pause, tick);
        },
        move |markers| {
            if let Ok(mut shown) = diagnostics.try_write() {
                *shown = kept(markers);
            }
        },
    )
    .await;
    match opened {
        Ok(playground) => {
            *editors.borrow_mut() = Some(Rc::new(playground));
            ready.set(true);
        }
        Err(error) => fault.set(Some(not_loaded(&error))),
    }
}

/// The Tool's state, which lives as long as the body is shown.
#[component]
pub(crate) fn Playground() -> Element {
    let editors: Editors = use_hook(Rc::default);
    let pause = use_hook(|| Rc::new(RefCell::new(None::<Timeout>)));
    let tick = use_signal(|| 0_u32);
    // The changes of the document, and the count the output on screen was
    // asked for at: Copy takes the output only when they are equal.
    let edits = use_signal(|| 0_u32);
    let mut shown_for = use_signal(|| 0_u32);
    let diagnostics = use_signal(Vec::<Diagnostic>::new);
    let mut output = use_signal(String::new);
    let ready = use_signal(|| false);
    let mut fault = use_signal(|| None::<String>);

    // Reads no signal, so it runs once: after the first render is in the page.
    let opening = Rc::clone(&editors);
    use_effect(move || {
        let (editors, pause) = (Rc::clone(&opening), Rc::clone(&pause));
        spawn(open(editors, pause, tick, edits, diagnostics, ready, fault));
    });

    // The JavaScript is asked for when the editors open and after each rest.
    // A new ask takes the one before it back, so the last wins. The pane keeps
    // the last output while it runs, and a failed ask clears it (#863).
    let asking = Rc::clone(&editors);
    use_resource(move || {
        let _ = tick();
        let playground = ready().then(|| asking.borrow().clone()).flatten();
        async move {
            let Some(playground) = playground else {
                return;
            };
            let asked_at = *edits.peek();
            let answer = playground.emit().await;
            if answer.is_err() {
                toast::error("Failed to transpile TypeScript");
            }
            let Emitted {
                output: js,
                fault: said,
            } = emitted(answer);
            output.set(js);
            shown_for.set(asked_at);
            if *fault.peek() != said {
                fault.set(said);
            }
        }
    });

    // The read-only editor shows what the output says.
    let showing = Rc::clone(&editors);
    use_effect(move || {
        let text = output();
        let playground = ready().then(|| showing.borrow().clone()).flatten();
        if let Some(playground) = playground
            && playground.set_output(&text).is_err()
        {
            // The diagnostics are still the TypeScript worker's, so this is no fault of the status slot.
            toast::error("Failed to show the JavaScript output");
        }
    });

    rsx! {
        Screen {
            diagnostics: diagnostics(),
            copy: copyable(&output.read(), edits(), shown_for()).to_owned(),
            loading: !ready() && fault().is_none(),
            fault: fault(),
        }
    }
}
