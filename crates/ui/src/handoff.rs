//! The producing end of a Tool handoff (`CONTEXT.md` → Tool handoff; ADR-0035:
//! a Tool takes no `persist`). The Tool a channel is for takes the payload in
//! its shell, on its next mount.

pub use persist::{HandoffChannel, WriteFailed};

use crate::shells::local_store::LocalStore;

/// Leaves `payload` in this browser for the Tool that takes `channel`. A
/// refused write is reported, and the caller says so where the user is
/// (ADR-0032 decision 7): nothing will be waiting for the other Tool.
///
/// ```no_run
/// use ui::handoff::{HandoffChannel, publish};
///
/// let _ = publish(HandoffChannel::MermaidRenderer, "erDiagram");
/// ```
pub fn publish(channel: HandoffChannel, payload: &str) -> Result<(), WriteFailed> {
    persist::publish(&LocalStore, channel, payload)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Storage is the host's `Unsupported` here, so the write is refused.
    #[test]
    fn a_refused_write_is_reported() {
        assert_eq!(
            publish(HandoffChannel::MermaidRenderer, "erDiagram"),
            Err(WriteFailed)
        );
    }
}
