//! What a person does to the queue and the controls: add, remove, pick, change
//! a setting, go back, close. Each leaves the preview of the file that is now
//! to be previewed (`main`'s effect on `previewTarget` and `previewKey`).

use std::collections::VecDeque;
use std::time::Duration;

use dioxus::prelude::*;
use platform::file::FileRef;

use super::Controls;
use super::file::{Candidate, Item};
use super::preview::{DEBOUNCE, target};
use super::state::{BatchRun, Step};
use crate::primitives::toast;
use crate::shells::file_processor::accept;
use crate::shells::generator::Edit;

impl<C: Controls> BatchRun<C> {
    /// Takes the files picked or dropped, `main`'s `handleAdd`: the ones the
    /// Tool does not `accept` are a toast, and the others are queued.
    pub(super) fn add(self, files: &[FileRef]) {
        self.add_candidates(files.iter().map(Candidate::from_file).collect());
    }

    pub(super) fn add_candidates(self, files: Vec<Candidate>) {
        let mut s = self.s();
        let total = files.len();
        let valid: Vec<_> = files
            .into_iter()
            .filter(|file| accept::matches(s.hooks.accept, &file.name, &file.mime_type))
            .collect();
        if valid.len() < total {
            toast::error(s.hooks.reject_label);
        }
        if valid.is_empty() {
            return;
        }
        for candidate in valid {
            let id = *s.next_id.peek();
            s.next_id.set(id + 1);
            s.items.write().push(Item::new(id, candidate));
            s.unread.write().push_back(id);
        }
        s.step.set(Step::Queue);
        self.scan_unread();
        self.sync_preview();
    }

    /// Takes a file out of the queue, `main`'s `handleRemove`.
    pub(super) fn remove(self, id: u64) {
        let mut s = self.s();
        s.items.write().retain(|item| item.id != id);
        if *s.picked.peek() == Some(id) {
            s.picked.set(None);
        }
        self.sync_preview();
    }

    /// Previews this file, at once.
    pub(super) fn select(self, id: u64) {
        self.s().picked.set(Some(id));
        self.sync_preview();
    }

    /// A change to the controls, applied to the ones in use now, and a preview
    /// after they rest.
    pub(super) fn edit(self, edit: Edit<C>) {
        edit(&mut self.s().controls.write());
        self.ask_preview(Some(DEBOUNCE));
    }

    /// "Change settings": back to the queue, with the controls as they were.
    pub(super) fn back_to_queue(self) {
        let mut s = self.s();
        s.results.set(Vec::new());
        s.step.set(Step::Queue);
        s.preview.last.set(None);
        self.sync_preview();
    }

    /// The dialog closing: back to the upload area, with the controls as they
    /// were at the start. Everything being read or run is dropped, and with it
    /// the files held.
    pub(super) fn reset(self) {
        let mut s = self.s();
        s.scans.next();
        s.runs.next();
        s.preview.clear();
        s.preview.last.set(None);
        s.items.set(Vec::new());
        s.unread.set(VecDeque::new());
        s.reading.set(false);
        s.results.set(Vec::new());
        s.picked.set(None);
        s.picked_result.set(None);
        s.progress.set((0, 0));
        s.controls.set(s.initial.cloned());
        s.step.set(Step::Queue);
    }

    /// Previews again if the file to preview is not the one last asked for: at
    /// once, as `main` does for a file picked.
    pub(super) fn sync_preview(self) {
        let mut s = self.s();
        let id = target(&s.items.peek(), *s.picked.peek()).map(|item| item.id);
        if id != *s.preview.last.peek() {
            s.preview.last.set(id);
            self.ask_preview(None);
        }
    }

    /// Asks for the preview after `delay`, or says there is none to make: the
    /// controls are not complete, the queue is empty or a run is on.
    fn ask_preview(self, delay: Option<Duration>) {
        let s = self.s();
        let queued = *s.step.peek() == Step::Queue;
        let any = target(&s.items.peek(), *s.picked.peek()).is_some();
        if queued && any && (s.hooks.ready)(&s.controls.peek()) {
            s.preview.ask(delay, s.start);
        } else {
            s.preview.clear();
        }
    }
}
