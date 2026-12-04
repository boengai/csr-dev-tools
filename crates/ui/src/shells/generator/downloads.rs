//! What saves the files of a `files` output: a Download for each, and one for
//! all of them. The shell owns what saves and what Download all has waiting, so
//! a new run that replaces the files on show does not take back the ones asked
//! for, and a timer's turn is taken in the shell's own runtime, where a toast
//! can be shown.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use dioxus::logger::tracing::warn;
use dioxus::prelude::*;
use platform::timers::Timeout;

use super::files::GeneratorFile;
use crate::components::button::{Button, ButtonSize};
use crate::components::icons::DownloadIcon;
use crate::primitives::toast;

/// Browsers drop back-to-back programmatic downloads, so Download all spaces
/// them, as `main`'s `DOWNLOAD_ALL_STAGGER_MS`.
const STAGGER: Duration = Duration::from_millis(100);

/// The files Download all is waiting to save. Dropping them cancels them, which
/// is the shell closing.
#[derive(Clone, Default)]
struct Queue(Rc<RefCell<Vec<Timeout>>>);

impl PartialEq for Queue {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

/// What the shell hands its `files` output to save with.
#[derive(Clone, PartialEq)]
pub(super) struct Saver {
    /// Saves a file and says how it went in a toast. A callback, so that a
    /// timer's call is made in the runtime: a toast panics outside it.
    save: Callback<GeneratorFile>,
    queue: Queue,
}

/// The shell's saver. It lives as long as the shell does.
pub(super) fn use_saver() -> Saver {
    Saver {
        save: use_callback(|file: GeneratorFile| save(&file)),
        queue: use_hook(Queue::default),
    }
}

impl Saver {
    /// Saves the first file now and each next one a stagger after the one
    /// before. Asking again takes back the ones still waiting.
    fn save_all(&self, files: &[GeneratorFile]) {
        let mut waiting = self.queue.0.borrow_mut();
        waiting.clear();
        for (place, file) in (0_u32..).zip(files) {
            let (save, queued) = (self.save, file.clone());
            match Timeout::start(STAGGER * place, move || save.call(queued)) {
                Ok(timeout) => waiting.push(timeout),
                // The host has no timers, so it saves at once.
                Err(_) => save.call(file.clone()),
            }
        }
    }
}

/// Saves `file`, and says how it went in a toast.
fn save(file: &GeneratorFile) {
    match platform::download::save_bytes(file.value.as_bytes(), file.mime_type, &file.filename) {
        Ok(()) => toast::success(format!("Downloaded {}", file.filename)),
        Err(error) => {
            warn!("{} could not be saved: {error}", file.filename);
            toast::error(format!("Failed to create {}", file.filename));
        }
    }
}

/// A Download for each file, and Download all when there are several.
#[component]
pub(super) fn Downloads(files: Vec<GeneratorFile>, saver: Saver) -> Element {
    let all = {
        let (files, saver) = (files.clone(), saver.clone());
        move |()| saver.save_all(&files)
    };
    rsx! {
        div { class: "flex flex-wrap gap-2",
            for file in files.iter() {
                DownloadButton {
                    key: "{file.filename}",
                    label: format!("Download {}", file.filename),
                    on_click: {
                        let (save, file) = (saver.save, file.clone());
                        move |()| save.call(file.clone())
                    },
                }
            }
            if files.len() > 1 {
                DownloadButton { label: "Download all", on_click: all }
            }
        }
    }
}

#[component]
fn DownloadButton(label: String, on_click: EventHandler<()>) -> Element {
    rsx! {
        Button {
            size: ButtonSize::Small,
            icon: rsx! {
                DownloadIcon { size: 14 }
            },
            on_click,
            "{label}"
        }
    }
}
