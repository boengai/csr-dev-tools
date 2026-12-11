//! What the open dialog does with what the visitor does: `main`'s
//! `ProtobufContent` and the handlers of its orchestrator, apart from the
//! drawing. The state is a handful of signals, so it is `Copy` and its methods
//! are what the body's callbacks call.
//!
//! The codec runs once the visitor pauses after typing the source, and at once
//! for anything else that changes its input: the format, the message type, a
//! file, a schema that has been read. A run that is wanted supersedes one that
//! is waiting, as `main`'s `useToolComputation` does.

use std::time::Duration;

use dioxus::prelude::*;
use platform::timers::Timeout;
use registry::StorageKey;
use ui::saved_text::{SavedValue, use_saved_value};

use crate::codec::{Action, Input, Outcome, Types, read_types, run, selected};
use crate::session::{self, Fields};

/// How long the visitor must pause before a typed value is read, as on `main`'s
/// `useToolComputation`.
const PAUSE: Duration = Duration::from_millis(300);

/// The inputs a result was made for: a result is copied and downloaded only
/// while these are the inputs on screen.
#[derive(Clone, Default)]
struct Made {
    format: String,
    message_type: String,
    schema: String,
    source: String,
}

impl Made {
    fn of(action: Action, fields: &Fields, message_type: String) -> Self {
        Self {
            format: fields.format(action).to_owned(),
            message_type,
            schema: fields.schema.clone(),
            source: fields.source(action).to_owned(),
        }
    }

    fn is(&self, action: Action, fields: &Fields, message_type: &str) -> bool {
        self.format == fields.format(action)
            && self.message_type == message_type
            && self.schema == fields.schema
            && self.source == fields.source(action)
    }
}

#[derive(Clone, Copy)]
pub(crate) struct State {
    pub(crate) action: Action,
    pub(crate) fields: SavedValue<Fields>,
    pub(crate) types: Signal<Types>,
    pub(crate) outcome: Signal<Outcome>,
    /// The inputs `outcome` was made for.
    made_for: Signal<Made>,
    /// The schema `types` was read from, which is not the schema typed while
    /// that waits for its pause.
    read_of: Signal<String>,
    /// The run that is waiting for a pause, and the schema that is. Replacing
    /// a timer cancels the one before it, and closing the dialog cancels both.
    run_wait: Signal<Option<Timeout>>,
    read_wait: Signal<Option<Timeout>>,
}

/// The state of a dialog opened to `action`. The schema saved is read, and
/// the codec run, as the dialog opens, as `main` does on mount.
pub(crate) fn use_state(action: Action) -> State {
    let fields = use_saved_value::<Fields>(StorageKey::PROTOBUF_CODEC);
    let types = use_signal(|| read_types(&fields.get().schema));
    let outcome = use_signal(|| {
        let saved = fields.get();
        let types = types.peek();
        outcome_of(action, &saved, &types.names)
    });
    let made_for = use_signal(|| {
        let message_type = selected(&types.peek().names, &session::chosen());
        Made::of(action, &fields.get(), message_type)
    });
    let read_of = use_signal(|| fields.get().schema);
    // A file still being read when the dialog closes is not wanted.
    use_drop(|| {
        session::supersede_reads();
    });
    State {
        action,
        fields,
        types,
        outcome,
        made_for,
        read_of,
        run_wait: use_signal(|| None),
        read_wait: use_signal(|| None),
    }
}

/// What the codec makes of the fields, for the message type in use.
fn outcome_of(action: Action, fields: &Fields, names: &[String]) -> Outcome {
    let message_type = selected(names, &session::chosen());
    run(
        action,
        Input {
            schema: &fields.schema,
            message_type: &message_type,
            source: fields.source(action),
            format: fields.format(action),
        },
    )
}

impl State {
    /// Whether the result shown was made for the inputs on screen. It is not
    /// from an edit until its result lands: the pause after the source, a
    /// format or message type picked, and the schema's own pause, in which the
    /// message types are still the previous schema's.
    pub(crate) fn is_current(&self) -> bool {
        let fields = self.fields.get();
        *self.read_of.read() == fields.schema
            && self
                .made_for
                .read()
                .is(self.action, &fields, &self.message_type())
    }

    /// The message type in use.
    pub(crate) fn message_type(&self) -> String {
        selected(&self.types.read().names, &session::chosen())
    }

    pub(crate) fn save(&self, change: impl FnOnce(Fields) -> Fields) {
        let mut fields = self.fields;
        fields.set(change(fields.get()));
    }

    /// Runs the codec on what the fields hold now.
    pub(crate) fn run_now(&mut self) {
        self.run_wait.set(None);
        let fields = self.fields.get();
        let names = self.types.peek().names.clone();
        self.made_for.set(Made::of(
            self.action,
            &fields,
            selected(&names, &session::chosen()),
        ));
        self.outcome.set(outcome_of(self.action, &fields, &names));
    }

    /// The same after a pause. With nothing to run it clears the result at
    /// once.
    fn run_later(&mut self) {
        if self.nothing_to_run() {
            return self.run_now();
        }
        let mut state = *self;
        match Timeout::start(PAUSE, move || state.run_now()) {
            Ok(timeout) => self.run_wait.set(Some(timeout)),
            // The host has no timers, so it runs at once.
            Err(_) => self.run_now(),
        }
    }

    fn nothing_to_run(&self) -> bool {
        let fields = self.fields.get();
        let message_type = self.message_type();
        Input {
            schema: &fields.schema,
            message_type: &message_type,
            source: fields.source(self.action),
            format: fields.format(self.action),
        }
        .is_empty(self.action)
    }

    /// The schema was typed. It is saved at once and read after a pause, and
    /// the codec runs when it has been: a blank schema clears at once.
    pub(crate) fn type_schema(&mut self, schema: &str) {
        self.save(|fields| Fields {
            schema: schema.to_owned(),
            ..fields
        });
        self.read_wait.set(None);
        if ui::text::trim_js(schema).is_empty() {
            return self.read_now(schema);
        }
        let mut state = *self;
        let later = schema.to_owned();
        match Timeout::start(PAUSE, move || state.read_now(&later)) {
            Ok(timeout) => self.read_wait.set(Some(timeout)),
            // The host has no timers, so it reads at once.
            Err(_) => self.read_now(schema),
        }
    }

    /// The schema read, and the codec run against what it defines.
    fn read_now(&mut self, schema: &str) {
        self.types.set(read_types(schema));
        self.read_of.set(schema.to_owned());
        self.run_now();
    }

    pub(crate) fn type_source(&mut self, source: String) {
        session::supersede_reads();
        let action = self.action;
        self.save(|fields| fields.with_source(action, source));
        self.run_later();
    }

    pub(crate) fn pick_format(&mut self, format: String) {
        let action = self.action;
        self.save(|fields| fields.with_format(action, format));
        if !self.fields.get().source(action).is_empty() {
            self.run_now();
        }
    }

    pub(crate) fn pick_type(&mut self, message_type: String) {
        session::choose(message_type);
        self.run_now();
    }
}
