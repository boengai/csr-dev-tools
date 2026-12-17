//! The dialog's body: the state that lives while it is open, and the screen
//! drawn from it.

use dioxus::prelude::*;

use crate::codec::Outcome;
use crate::session;
use crate::state::use_state;
use crate::view::Screen;

/// What the dialog shows is the state of the dialog opened to the direction
/// the tile's button asked for. The error shown is one place's: a broken
/// editor outranks a schema that does not parse, which outranks a codec that
/// failed, and any of them hides a result that is stale.
#[component]
pub(crate) fn Body() -> Element {
    let action = session::asked();
    let mut state = use_state(action);
    let mut fault = use_signal(|| None::<String>);
    let fields = state.fields.get();
    let types = state.types.read().clone();
    let message_type = state.message_type();
    let outcome = state.outcome.read().clone();
    let codec_error = match &outcome {
        Outcome::Failed(message) => Some(message.clone()),
        _ => None,
    };
    let error = fault().or(types.error).or(codec_error);
    // `None` is no result; `Some("")` is a result of zero bytes.
    let result = match outcome {
        Outcome::Done(text) if error.is_none() => Some(text),
        _ => None,
    };
    let current = state.is_current();
    rsx! {
        Screen {
            action,
            schema: fields.schema.clone(),
            source: fields.source(action).to_owned(),
            format: fields.format(action).to_owned(),
            names: types.names,
            message_type,
            error,
            result,
            current,
            on_schema: move |text: String| state.type_schema(&text),
            on_source: move |text| state.type_source(text),
            on_format: move |value| state.pick_format(value),
            on_type: move |value| state.pick_type(value),
            on_files: move |files| state.upload(files),
            on_download: move |()| state.download(),
            on_fault: move |message| fault.set(Some(message)),
        }
    }
}
