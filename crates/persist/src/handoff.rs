//! The Tool handoff (ADR-0003, CONTEXT.md → Tool handoff): one Tool leaves a
//! payload for another to take on its next mount.
//!
//! The payload is raw text, not JSON, and a channel is read once. Both match
//! React's `publishHandoff` and `consumeHandoff`, so a payload left by either
//! build is taken by the other.

use crate::store::{ReadFailed, Store, WriteFailed};

/// Where a handoff key starts. The channel name follows it.
const KEY_PREFIX: &str = "csr-dev-tools-handoff-";

/// A channel a handoff travels on. A variant stands for one producer and one
/// consumer, and naming a channel that does not exist fails to compile, where
/// two string literals that differ by a letter would silently drop the
/// payload.
///
/// ```compile_fail,E0599
/// use persist::{HandoffChannel, MemoryStore, publish};
///
/// // `MermaidRender` is a typo of `MermaidRenderer`.
/// let _ = publish(&MemoryStore::default(), HandoffChannel::MermaidRender, "x");
/// ```
///
/// The same call with the real name compiles, so the one above fails for the
/// typo alone:
///
/// ```
/// use persist::{HandoffChannel, MemoryStore, publish};
///
/// let _ = publish(&MemoryStore::default(), HandoffChannel::MermaidRenderer, "x");
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HandoffChannel {
    /// DB Diagram's "Open in Mermaid Renderer": the generated Mermaid text.
    MermaidRenderer,
}

impl HandoffChannel {
    /// Every channel. A new variant is added here too, which the key list test
    /// reads to hold each channel to `e2e/stored-values/keys.json`.
    pub const ALL: &'static [Self] = &[Self::MermaidRenderer];

    /// The key this channel's payload is kept under.
    pub fn key(self) -> String {
        let name = match self {
            Self::MermaidRenderer => "mermaid-renderer",
        };
        format!("{KEY_PREFIX}{name}")
    }
}

/// Leave `payload` for the next [`consume`] of `channel`. A payload still
/// waiting on the channel is replaced, so a consumer only ever sees the last
/// one published. The empty text is a payload like any other.
///
/// A refused write (storage full or unavailable) is reported, and the
/// producer shows it as an error where the user is (ADR-0032 decision 7),
/// since nothing will be waiting for the consumer.
pub fn publish(
    store: &dyn Store,
    channel: HandoffChannel,
    payload: &str,
) -> Result<(), WriteFailed> {
    store.set(&channel.key(), payload)
}

/// Take the payload waiting on `channel`: it is returned and removed in the
/// same call, so a second `consume` finds nothing (`Ok(None)`). That stops a
/// stale payload from seeding a later visit to the same Tool.
///
/// `Ok(None)` is a channel nobody published on. `Ok(Some(""))` is a published
/// empty payload, which is taken and cleared as well. When storage cannot be
/// read, nothing is removed and [`ReadFailed`] is returned: a payload may
/// still be waiting, and the next mount can take it.
///
/// [`ReadFailed`] is returned too when storage reads the payload but refuses
/// to delete it ([`Store::try_remove`], #724). The payload is not handed over
/// then: it would stay in storage and seed every later visit to the Tool.
/// React throws at that point, which ADR-0032 decision 7 says not to copy. The
/// next mount tries again, and takes the payload once a delete goes through.
pub fn consume(store: &dyn Store, channel: HandoffChannel) -> Result<Option<String>, ReadFailed> {
    let key = channel.key();
    let payload = store.get(&key)?;
    if payload.is_some() {
        store.try_remove(&key).map_err(|WriteFailed| ReadFailed)?;
    }
    Ok(payload)
}
