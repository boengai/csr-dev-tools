//! The options a Tool saves (ADR-0032 §5–7): `main`'s `useToolFields` with a
//! `storageKey`. They are read on mount and written at once as they change,
//! which is `setFieldsImmediate`; a pause for typing (`setFields`) comes with
//! the first Tool that types an option. The output is never saved.

use std::cell::RefCell;
use std::rc::Rc;

use dioxus::prelude::*;
use persist::{Saved, Store};
use registry::StorageKey;

use super::props::Options;
use crate::shells::local_store::LocalStore;

/// Opens the store a Tool saves in.
pub(super) type Open = fn() -> Rc<dyn Store>;

/// What a shell draws: a Tool's props, whichever run and output they are for,
/// and where it saves.
#[derive(Props)]
pub(super) struct ShellProps<T: Clone + PartialEq + 'static> {
    pub(super) tool: T,
    pub(super) open: Open,
}

impl<T: Clone + PartialEq> Clone for ShellProps<T> {
    fn clone(&self) -> Self {
        Self {
            tool: self.tool.clone(),
            open: self.open,
        }
    }
}

impl<T: Clone + PartialEq> PartialEq for ShellProps<T> {
    fn eq(&self, other: &Self) -> bool {
        self.tool == other.tool && std::ptr::fn_addr_eq(self.open, other.open)
    }
}

/// `localStorage`.
pub(super) fn open_local() -> Rc<dyn Store> {
    Rc::new(LocalStore)
}

/// Where a Tool saves, and what it last read or wrote under its key.
pub(super) struct Saving<O> {
    store: Rc<dyn Store>,
    saved: RefCell<Saved<O>>,
}

impl<O: Options> Saving<O> {
    /// The saving under `key`, and the options it holds, laid over the
    /// defaults: a part that is absent or damaged takes its default. Reading
    /// never writes.
    pub(super) fn open(store: Rc<dyn Store>, key: StorageKey) -> (Rc<Self>, O) {
        let (saved, options) = Saved::<O>::read(&*store, key.as_str());
        let saving = Self {
            store,
            saved: RefCell::new(saved),
        };
        (Rc::new(saving), options)
    }

    /// Saves `options`. A write that fails changes nothing: the Tool keeps
    /// working with the options in memory (ADR-0032 §7).
    pub(super) fn write(&self, options: &O) {
        let written = self.saved.borrow_mut().write(&*self.store, options);
        written.unwrap_or(());
    }
}
