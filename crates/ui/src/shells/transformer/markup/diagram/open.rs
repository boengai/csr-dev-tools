//! What the Tool opens on: its saved source, after an older draft is moved to
//! the key (ADR-0032 decision 3), or the Tool handoff waiting for it, which
//! wins over the saved source and is read once (`CONTEXT.md` → Tool handoff).

use std::rc::Rc;

use persist::{HandoffChannel, Store, consume, migrate_mermaid_draft};

use super::Diagrammed;
use crate::shells::local_store::LocalStore;
use crate::shells::transformer::run::{Opened, SavedSource};
use crate::shells::transformer::saved::{Fields, Saving};

pub(super) fn open_diagram<D: Diagrammed>(key: &'static str) -> Opened {
    let store: Rc<dyn Store> = Rc::new(LocalStore);
    open_from(&store, D::OLDER_KEY.as_str(), key)
}

/// A handoff that is not empty is the source, and is saved at once. If it
/// cannot be saved, it is still what the Tool opens on, and the next flush
/// tries again.
pub(super) fn open_from(store: &Rc<dyn Store>, older_key: &str, key: &str) -> Opened {
    migrate_mermaid_draft(&**store, older_key, key);
    let (saving, saved, choice) = Saving::<Fields>::open(Rc::clone(store), key);
    let handed = consume(&**store, HandoffChannel::MermaidRenderer)
        .ok()
        .flatten()
        .filter(|handed| !handed.is_empty());
    let source = match handed {
        Some(handed) => {
            saving.hold(handed.clone(), String::new());
            saving.flush();
            handed
        }
        None => saved,
    };
    (saving, source, choice)
}
