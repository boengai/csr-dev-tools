//! The golden Mermaid handoff: what taking it returns and leaves in storage.
//! Seeding the editor with it, and saving it over the draft, are the Mermaid
//! Renderer's own (#135).

use persist::{HandoffChannel, MemoryStore, consume};

use crate::contract::{Entry, golden};

pub(crate) fn is_handoff(entry: &Entry) -> bool {
    entry.shape == "handoff"
}

#[test]
fn taking_the_handoff_returns_what_the_tool_opens_with_and_clears_only_its_key() {
    let entries = golden().unwrap().entries.into_iter();
    let entries: Vec<Entry> = entries.filter(is_handoff).collect();
    assert_eq!(entries.len(), 1);
    for entry in entries {
        let store: MemoryStore = entry.stored.clone().into_iter().collect();
        let taken = consume(&store, HandoffChannel::MermaidRenderer);
        assert_eq!(taken.unwrap().as_deref(), entry.expected["source"].as_str());

        let mut left = entry.stored.clone();
        left.remove(&HandoffChannel::MermaidRenderer.key());
        assert_eq!(store.snapshot(), left, "{}", entry.id);
        assert_eq!(consume(&store, HandoffChannel::MermaidRenderer), Ok(None));
    }
}
