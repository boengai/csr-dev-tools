//! The editor and what the page shows of it. Every change goes through
//! [`Session::edit`] or [`Session::navigate`], which then tell the signals what
//! changed. The editor has no timer: the 3 s autosave is here.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use dioxus::prelude::*;
use logic_diagram::{
    AUTOSAVE_MS, DiagramDocument, DiagramEditor, DiagramIndexEntry, StorageStatus,
};
use platform::events::{Listener, on_page_hide};
use platform::timers::Timeout;

use crate::adapters;

/// What the page shows of the editor.
#[derive(Clone, Copy)]
pub(crate) struct Session {
    editor: CopyValue<Rc<RefCell<DiagramEditor>>>,
    pub(crate) document: Signal<DiagramDocument>,
    pub(crate) status: Signal<StorageStatus>,
    /// The saved diagrams, newest first.
    pub(crate) index: Signal<Vec<DiagramIndexEntry>>,
    timer: Signal<Option<Timeout>>,
    autosave: Callback<Session>,
}

fn newest_first(mut index: Vec<DiagramIndexEntry>) -> Vec<DiagramIndexEntry> {
    index.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));
    index
}

impl Session {
    /// The editor to ask for an export. It must not be changed through this.
    pub(crate) fn read<T>(self, ask: impl FnOnce(&DiagramEditor) -> T) -> T {
        ask(&self.editor.read().borrow())
    }

    fn run<T>(self, change: impl FnOnce(&mut DiagramEditor) -> T) -> (T, bool, bool) {
        let Self {
            mut document,
            mut status,
            editor,
            ..
        } = self;
        let editor = editor.read();
        let mut editor = editor.borrow_mut();
        let done = change(&mut editor);
        let changed = *document.peek() != *editor.document();
        if changed {
            document.set(editor.document().clone());
        }
        if *status.peek() != editor.storage_status() {
            status.set(editor.storage_status());
        }
        (done, changed, editor.autosave_pending())
    }

    /// A user's change to the diagram. A save follows 3 s after the last one.
    pub(crate) fn edit<T>(mut self, change: impl FnOnce(&mut DiagramEditor) -> T) -> T {
        let (done, changed, due) = self.run(change);
        if changed && due {
            let autosave = self.autosave;
            let wait = Duration::from_millis(u64::from(AUTOSAVE_MS));
            // Replacing the timer cancels the one before it.
            self.timer
                .set(Timeout::start(wait, move || autosave.call(self)).ok());
        }
        done
    }

    /// A change that reads or writes the saved diagrams at once: a load, a new
    /// or deleted diagram, a rename, a save. What is not saved yet is saved
    /// first, so that another diagram takes no edit with it. It restarts no
    /// timer.
    pub(crate) fn navigate(mut self, change: impl FnOnce(&mut DiagramEditor)) {
        self.run(DiagramEditor::flush);
        self.run(change);
        let index = newest_first(self.read(DiagramEditor::list_diagrams));
        if *self.index.peek() != index {
            self.index.set(index);
        }
    }

    pub(crate) fn flush(self) {
        self.navigate(DiagramEditor::flush);
    }
}

/// The editor of the open dialog: the last diagram is loaded when it opens,
/// and what is not saved yet is saved when it closes or the page goes.
pub(crate) fn use_session() -> Session {
    use_session_over(adapters::editor)
}

/// [`use_session`] with the editor `make` gives.
pub(crate) fn use_session_over(make: impl FnOnce() -> DiagramEditor) -> Session {
    let editor = use_hook(|| Rc::new(RefCell::new(make())));
    let held = use_hook(|| CopyValue::new(Rc::clone(&editor)));
    let document = use_signal(DiagramDocument::default);
    let status = use_signal(|| StorageStatus::Ok);
    let index = use_signal(Vec::new);
    let timer = use_signal(|| None);
    let autosave = use_callback(Session::flush);
    let session = Session {
        editor: held,
        document,
        status,
        index,
        timer,
        autosave,
    };
    let leaving = use_callback(move |()| session.flush());
    use_hook(move || Rc::new(on_page_hide(move || leaving.call(())).ok()) as Rc<Option<Listener>>);
    // Reads no signal, so it runs once.
    use_effect(move || session.navigate(DiagramEditor::bootstrap));
    // The signals may be gone by now, so only the editor is asked.
    use_drop(move || {
        let mut editor = editor.borrow_mut();
        editor.flush();
        editor.dispose();
    });
    session
}
