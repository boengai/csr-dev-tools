use std::marker::PhantomData;

use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value};

use crate::envelope::Envelope;
use crate::json;
use crate::rebase::rebase;
use crate::restore::restore;
use crate::store::{Store, WriteFailed};

/// One saved value under one key: what a shell's `storage_key` reads on mount
/// and writes after. `T` is the Tool's own fields struct, and `T::default()`
/// is its schema (ADR-0032 decision 5), so its fields are declared in the
/// order React saves them. An `Option` field takes `skip_serializing_if`: by
/// React's rule a `null` default takes only `null`, so one written as `null`
/// would never restore.
///
/// It remembers what storage held, so a write keeps React's key order and the
/// fields `T` does not name.
pub struct Saved<T> {
    key: String,
    /// The Zustand store version, for a value kept in its envelope.
    envelope: Option<u32>,
    /// What storage holds, or will after the next write.
    stored: Value,
    /// The part of `stored` that `T` holds, as `T` serializes it.
    typed: Value,
    value: PhantomData<T>,
}

impl<T: Serialize + DeserializeOwned + Default> Saved<T> {
    /// The value saved under `key`, laid over the default. What is absent,
    /// unreadable or of the wrong type takes its default. Reading never writes.
    pub fn read(store: &dyn Store, key: &str) -> (Self, T) {
        let stored = json::read(store, key);
        Self::restored(key, None, stored)
    }

    /// The `state` of a Zustand store that has no migration, saved at
    /// `version`: a state saved at another version is dropped.
    pub fn read_envelope(store: &dyn Store, key: &str, version: u32) -> (Self, T) {
        let envelope = Envelope::of(json::read(store, key));
        let state = if envelope.is_other_than(version) {
            None
        } else {
            envelope.state
        };
        Self::restored(key, Some(version), state)
    }

    fn restored(key: &str, envelope: Option<u32>, stored: Option<Value>) -> (Self, T) {
        let (value, stored) = restore::<T>(stored);
        let saved = Self {
            key: key.to_owned(),
            envelope,
            stored,
            // With no JSON to compare with, every field of the next write
            // counts as changed, and the unnamed ones still stay.
            typed: serialized(&value).unwrap_or_else(|_| Value::Object(Map::new())),
            value: PhantomData,
        };
        (saved, value)
    }

    pub fn write(&mut self, store: &dyn Store, value: &T) -> Result<(), WriteFailed> {
        let now = serialized(value)?;
        self.stored = rebase(self.stored.take(), &self.typed, now.clone());
        self.typed = now;
        self.put(store)
    }

    /// Saves `T::default()` alone, as a Tool's Reset does: unnamed fields go.
    pub fn reset(&mut self, store: &dyn Store) -> Result<(), WriteFailed> {
        self.typed = serialized(&T::default())?;
        self.stored = self.typed.clone();
        self.put(store)
    }

    fn put(&self, store: &dyn Store) -> Result<(), WriteFailed> {
        let stored = self.stored.clone();
        let stored = match self.envelope {
            Some(version) => Envelope::wrap(stored, version),
            None => stored,
        };
        json::write(store, &self.key, &stored)
    }
}

/// `value` as JSON. One that has none is never written: there is nothing to
/// put over what storage holds.
fn serialized(value: &impl Serialize) -> Result<Value, WriteFailed> {
    serde_json::to_value(value).map_err(|_| WriteFailed)
}
