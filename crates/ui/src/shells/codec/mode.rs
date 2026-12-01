//! What a Codec Tool hands its shell: its modes, `main`'s `CodecMode`, and the
//! key its mode is saved under.

use registry::StorageKey;

/// A Tool's `compute` for one mode: the output for a source that is not
/// blank, or why there is none. The reason shows in the status slot, never in
/// a toast.
pub type Convert = fn(&str) -> Result<String, String>;

/// [`Convert`] for a Tool with a control (`main`'s `sourceToolbarSlot`): it
/// takes the source, and the value of the control, as text. A select's is the
/// `value` of the option chosen.
pub type ConvertWith = fn(&str, &str) -> Result<String, String>;

/// What converts a mode's source: a [`Convert`], or a [`ConvertWith`] that is
/// handed the value of the Tool's control. The shell is one thing for both, so
/// it takes the type of the conversion as a parameter, and a Tool with no
/// control never holds one.
pub trait Convertible: Copy + 'static {
    /// The output for `source`, given the value of the control (`""` for a
    /// Tool that has none).
    fn run(self, source: &str, control: &str) -> Result<String, String>;

    /// Whether `other` is the same function.
    fn same(self, other: Self) -> bool;
}

impl Convertible for Convert {
    fn run(self, source: &str, _control: &str) -> Result<String, String> {
        self(source)
    }

    fn same(self, other: Self) -> bool {
        std::ptr::fn_addr_eq(self, other)
    }
}

impl Convertible for ConvertWith {
    fn run(self, source: &str, control: &str) -> Result<String, String> {
        self(source, control)
    }

    fn same(self, other: Self) -> bool {
        std::ptr::fn_addr_eq(self, other)
    }
}

/// One direction of a Codec Tool, `main`'s `CodecMode`. Each mode has its own
/// labels, its own saved source and its own `compute`, so a Tool has no match
/// on a mode's key. It is [`CodecMode`] for a Tool with no control and
/// [`ChosenMode`] for one with a control.
#[derive(Clone, Copy)]
pub struct Mode<F = Convert> {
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
    pub convert: F,
}

/// A mode of a Tool with no control: the conversion takes the source.
pub type CodecMode = Mode<Convert>;

/// A mode of a Tool with a control: the conversion takes the source and the
/// value of the control.
pub type ChosenMode = Mode<ConvertWith>;

impl<F: Convertible> PartialEq for Mode<F> {
    fn eq(&self, other: &Self) -> bool {
        self.convert.same(other.convert)
            && (self.key, self.label, self.source_key) == (other.key, other.label, other.source_key)
            && (self.source_label, self.source_placeholder)
                == (other.source_label, other.source_placeholder)
            && (self.result_label, self.result_placeholder)
                == (other.result_label, other.result_placeholder)
    }
}

/// What a Codec Tool hands its shell.
#[derive(Clone, Copy)]
pub struct CodecProps<F: 'static = Convert> {
    pub description: Option<&'static str>,
    /// Where the open mode is saved, `main`'s
    /// `csr-dev-tools-<modeStorageKey>-mode`.
    pub mode_key: StorageKey,
    /// The Tool's modes, in the order their buttons show. There is at least
    /// one, and the first opens when no mode is saved, or one the Tool does
    /// not have.
    pub modes: &'static [Mode<F>],
}

/// Two props are the same when they point at the same modes: a Tool's are
/// constants, and comparing each label of each mode would cost every Tool's
/// module the code to do it.
impl<F: 'static> PartialEq for CodecProps<F> {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self.modes, other.modes)
            && self.mode_key == other.mode_key
            && self.description == other.description
    }
}
