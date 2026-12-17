//! Zustand's `persist` envelope, `{"state": …, "version": n}`, which the
//! layout and settings stores keep (ADR-0032 decision 1).

use std::cmp::Ordering;

use serde_json::{Map, Value};

/// A stored envelope, taken apart. The default is one that holds nothing.
#[derive(Default)]
pub(crate) struct Envelope {
    pub(crate) state: Option<Value>,
    /// `None` when absent or not a number, which Zustand takes as current.
    pub(crate) version: Option<f64>,
}

impl Envelope {
    /// What is not an object has neither part.
    pub(crate) fn of(stored: Option<Value>) -> Self {
        let Some(Value::Object(mut fields)) = stored else {
            return Self::default();
        };
        Self {
            version: fields.get("version").and_then(Value::as_f64),
            state: fields.remove("state"),
        }
    }

    /// Whether it was written by another version of the store. Zustand
    /// migrates such a state, and drops it where the store has no migration.
    pub(crate) fn is_other_than(&self, current: u32) -> bool {
        let order = self
            .version
            .and_then(|v| v.partial_cmp(&f64::from(current)));
        order.is_some_and(Ordering::is_ne)
    }

    pub(crate) fn wrap(state: Value, version: u32) -> Value {
        let mut envelope = Map::new();
        envelope.insert("state".to_owned(), state);
        envelope.insert("version".to_owned(), version.into());
        Value::Object(envelope)
    }
}
