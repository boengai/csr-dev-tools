//! `main`'s `editor.spec.ts` and `editor.persistence.spec.ts`. The debounce is
//! the caller's: where a spec advanced a fake timer, these check that a save is
//! due, and `flush` is the timer firing.

#[path = "../support/fake_codecs.rs"]
#[cfg(test)]
mod fake_codecs;

#[cfg(test)]
mod autosave;
#[cfg(test)]
mod damaged;
#[cfg(test)]
mod diagrams;
#[cfg(test)]
mod editing;
#[cfg(test)]
mod failures;
#[cfg(test)]
mod rig;
