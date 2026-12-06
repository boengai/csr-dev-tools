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

use dioxus::logger::tracing::warn;
use dioxus::prelude::*;
use platform::file::FileRef;
use platform::timers::Timeout;
use registry::StorageKey;
use ui::primitives::toast;
use ui::saved_text::{SavedValue, use_saved_value};

use crate::codec::{Action, Input, Outcome, Types, download, read_types, run, selected, utf8_text};
use crate::session::{self, Fields};

/// How long the visitor must pause before a typed value is read, as on `main`'s
/// `useToolComputation`.
const PAUSE: Duration = Duration::from_millis(300);

#[derive(Clone, Copy)]
pub(crate) struct State {
    pub(crate) action: Action,
    pub(crate) fields: SavedValue<Fields>,
    pub(crate) types: Signal<Types>,
    pub(crate) outcome: Signal<Outcome>,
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
    State {
        action,
        fields,
        types,
        outcome,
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
    /// The message type in use.
    pub(crate) fn message_type(&self) -> String {
        selected(&self.types.read().names, &session::chosen())
    }

    fn save(&self, change: impl FnOnce(Fields) -> Fields) {
        let mut fields = self.fields;
        fields.set(change(fields.get()));
    }

    /// Runs the codec on what the fields hold now.
    pub(crate) fn run_now(&mut self) {
        self.run_wait.set(None);
        let outcome = outcome_of(self.action, &self.fields.get(), &self.types.peek().names);
        self.outcome.set(outcome);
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
        .is_empty()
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
        self.run_now();
    }

    pub(crate) fn type_source(&mut self, source: String) {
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

    /// Takes the first file picked, `main`'s `handleUpload`. A file that
    /// cannot be read is a toast.
    pub(crate) fn upload(&self, files: Vec<FileRef>) {
        let Some(file) = files.into_iter().next() else {
            return;
        };
        let mut state = *self;
        spawn(async move {
            match file.read().await {
                Ok(bytes) => state.uploaded(&bytes),
                Err(error) => {
                    warn!("a file could not be read: {error}");
                    toast::error("Failed to read file");
                }
            }
        });
    }

    /// The bytes of the file: the source of an encode, as text. A decode
    /// reads the bytes as they are, unless they are text in a format the
    /// Tool knows, which sets the format too.
    pub(crate) fn uploaded(&mut self, bytes: &[u8]) {
        let action = self.action;
        let text = utf8_text(bytes);
        match action {
            Action::Encode => self.save(|fields| fields.with_source(action, text)),
            Action::Decode => {
                let detected = logic_parsers::detect_protobuf_format(&text);
                let value = if detected == "binary" {
                    bytes.iter().map(|&byte| char::from(byte)).collect()
                } else {
                    text
                };
                let format = detected.clone();
                self.save(|fields| {
                    fields
                        .with_format(action, format)
                        .with_source(action, value)
                });
                toast::success(format!("Auto-detected format: {detected}"));
            }
        }
        self.run_now();
    }

    /// Download, `main`'s `handleDownload`: the result, and a toast that says
    /// how it went.
    pub(crate) fn download(&self) {
        let Outcome::Done(result) = self.outcome.peek().clone() else {
            return;
        };
        if result.is_empty() {
            return;
        }
        let fields = self.fields.get();
        let stamp = platform::date::now().unwrap_or_default();
        let file = download(
            self.action,
            &result,
            &self.message_type(),
            fields.format(self.action),
            stamp,
        );
        match platform::download::save_bytes(&file.bytes, file.mime_type, &file.name) {
            Ok(()) => toast::success(format!("Downloaded {}", file.name)),
            Err(error) => {
                warn!("a file could not be saved: {error}");
                toast::error("Failed to download file");
            }
        }
    }
}
