//! What a Codec Tool hands its shell: its modes, `main`'s `CodecMode`, and the
//! key its mode is saved under.

use registry::StorageKey;

/// A Tool's `compute` for one mode: the output for a source that is not
/// blank, or why there is none. The reason shows in the status slot, never in
/// a toast.
pub type Convert = fn(&str) -> Result<String, String>;

/// One direction of a Codec Tool, `main`'s `CodecMode`. Each mode has its own
/// labels, its own saved source and its own `compute`, so a Tool has no match
/// on a mode's key.
#[derive(Clone, Copy)]
pub struct CodecMode {
    /// What is saved as the open mode (`"decode"`), and the mode's name in a
    /// deep link. It is unique in its Tool.
    pub key: &'static str,
    /// Names the mode's button "`label` mode", and the Tool while the mode is
    /// open: its title and the button on its tile.
    pub label: &'static str,
    pub source_label: &'static str,
    /// A sample input.
    pub source_placeholder: &'static str,
    /// Names the output, as the mode's source is named for what goes in.
    pub result_label: &'static str,
    /// The empty state, phrased as an instruction ("Enter text to URL-encode
    /// it").
    pub result_placeholder: &'static str,
    /// Where the mode's source is saved, `main`'s
    /// `csr-dev-tools-<prefix>-<mode>-source`. `None` for a Tool whose source
    /// is sensitive and is never written, `main`'s `persistSource: false`.
    pub source_key: Option<StorageKey>,
    pub convert: Convert,
}

impl PartialEq for CodecMode {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::fn_addr_eq(self.convert, other.convert)
            && (self.key, self.label, self.source_key) == (other.key, other.label, other.source_key)
            && (self.source_label, self.source_placeholder)
                == (other.source_label, other.source_placeholder)
            && (self.result_label, self.result_placeholder)
                == (other.result_label, other.result_placeholder)
    }
}

/// What a Codec Tool hands its shell.
#[derive(Clone, Copy, PartialEq)]
pub struct CodecProps {
    pub description: Option<&'static str>,
    /// Where the open mode is saved, `main`'s
    /// `csr-dev-tools-<modeStorageKey>-mode`.
    pub mode_key: StorageKey,
    /// The Tool's modes, in the order their buttons show. There is at least
    /// one, and the first opens when no mode is saved, or one the Tool does
    /// not have.
    pub modes: &'static [CodecMode],
}
