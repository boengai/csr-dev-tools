//! The two things the queue does with its files, one file at a time: reading
//! each for its size and thumbnail as it is added (`main`'s `readSize`), and
//! Process, which makes the file of each (`main`'s `handleRun`). Neither holds
//! more than the file it is on: its bytes and its decoded image are let go
//! before the next is read.

use std::collections::VecDeque;
use std::rc::Rc;

use dioxus::prelude::*;

use super::Controls;
use super::file::Item;
use super::load::{UNREADABLE, load_source, scan};
use super::made::Made;
use super::names::Names;
use super::state::{BatchRun, Finished, Hooks, Outcome, Step};
use crate::primitives::toast;

impl<C: Controls> BatchRun<C> {
    /// Reads the files added, in the order they were added. One scan runs at a
    /// time: a pick of a thousand files is read one by one, where `main` starts
    /// every decode at once.
    pub(super) fn scan_unread(self) {
        let mut s = self.s();
        if *s.reading.peek() {
            return;
        }
        s.reading.set(true);
        let ticket = s.scans.next();
        let (items, unread, mut reading) = (s.items, s.unread, s.reading);
        s.scans
            .show_later(scan_all(items, unread), ticket, move |()| {
                reading.set(false);
            });
    }

    /// Process: makes the file of each, `main`'s `handleRun`. Pressing it does
    /// nothing with no files, with the controls not complete, or while a run is on.
    pub(super) fn process_all(self) {
        let mut s = self.s();
        let queue = s.items.cloned();
        let controls = s.controls.cloned();
        if queue.is_empty() || self.step() != Step::Queue || !(s.hooks.ready)(&controls) {
            return;
        }
        // The preview's image is not needed for a run, and is a file's worth
        // of memory.
        s.preview.clear();
        let ticket = s.runs.next();
        s.results.set(Vec::new());
        s.progress.set((0, queue.len()));
        s.step.set(Step::Processing);
        s.runs.show_later(
            run_all(queue, controls, s.hooks, s.progress),
            ticket,
            move |finished| self.finish(finished),
        );
    }

    /// What a run came to. Pressing Process is an action, so its total failure
    /// is a toast, and the queue stays for another try.
    fn finish(self, finished: Vec<Finished>) {
        let mut s = self.s();
        if finished.iter().all(|file| file.made().is_none()) {
            toast::error(s.hooks.failure_label);
            s.step.set(Step::Queue);
            s.preview.last.set(None);
            self.sync_preview();
            return;
        }
        s.results.set(finished.into_iter().map(Rc::new).collect());
        s.picked_result.set(None);
        s.step.set(Step::Results);
    }
}

/// Scans the files of `unread` until none is left, taking each from the queue
/// when its turn comes: a file removed meanwhile is skipped, and one removed
/// while it is read is dropped with what was read of it.
async fn scan_all(mut items: Signal<Vec<Item>>, mut unread: Signal<VecDeque<u64>>) {
    loop {
        let Some(id) = unread.write().pop_front() else {
            break;
        };
        let item = items.peek().iter().find(|item| item.id == id).cloned();
        let Some(item) = item else { continue };
        let scanned = scan(&item).await;
        let mut queue = items.write();
        if let (Some(found), Some(scanned)) =
            (queue.iter_mut().find(|found| found.id == id), scanned)
        {
            found.dims = Some(scanned.dims);
            found.thumb = scanned.thumb.map(Rc::new);
        }
    }
}

/// Makes the file of each in turn, saying how far it has got. A file the Tool
/// fails, or that cannot be read, is listed with its reason, and the rest go on.
async fn run_all<C: Controls>(
    queue: Vec<Item>,
    controls: C,
    hooks: Hooks<C>,
    mut progress: Signal<(usize, usize)>,
) -> Vec<Finished> {
    let total = queue.len();
    let mut names = Names::default();
    let mut finished = Vec::with_capacity(total);
    for item in queue {
        let outcome = one(&item, &controls, hooks, &mut names).await;
        finished.push(Finished { item, outcome });
        progress.set((finished.len(), total));
    }
    finished
}

/// One file: read and decoded, handed to the Tool, and named. Its image is let
/// go when this returns.
async fn one<C: Controls>(
    item: &Item,
    controls: &C,
    hooks: Hooks<C>,
    names: &mut Names,
) -> Outcome {
    let source = match load_source(item).await {
        Ok(source) => source,
        Err(reason) => return Outcome::Failed(reason),
    };
    match (hooks.process)(Rc::clone(&source), controls.clone()).await {
        Ok(output) => {
            // Two inputs can share a base name: keep both instead of overwriting.
            let name = names.claim(&(hooks.output_name)(&source, controls));
            Outcome::Done(Rc::new(Made::new(name, output)))
        }
        Err(reason) if reason.is_empty() => Outcome::Failed(UNREADABLE.to_owned()),
        Err(reason) => Outcome::Failed(reason),
    }
}
