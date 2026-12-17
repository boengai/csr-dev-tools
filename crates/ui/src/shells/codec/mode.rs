//! What a Codec Tool hands its shell: its modes, `main`'s `CodecMode`, and the
//! key its mode is saved under.

use std::future::Future;
use std::pin::Pin;

use dioxus::prelude::*;
use registry::StorageKey;

/// A Tool's `compute` for one mode: the output for a source that is not
/// blank, or why there is none. The reason shows in the status slot, never in
/// a toast.
pub type Convert = fn(&str) -> Result<String, String>;

/// [`Convert`] for a Tool with a control (`main`'s `sourceToolbarSlot`): it
/// takes the source, and the value of the control, as text. A select's is the
/// `value` of the option chosen.
pub type ConvertWith = fn(&str, &str) -> Result<String, String>;

/// What a conversion that has notices gives: the output, and the warnings that
/// go with it (`main`'s `notices`, from a result that holds them), which show
/// in the status slot beside the output, never in place of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Noted {
    pub text: String,
    /// Each is a status for assistive technology, and none shows beside an
    /// error, which says there is no output.
    pub notices: Vec<String>,
}

/// [`Convert`] for a Tool whose conversion warns, as `.env`'s does of a line it
/// cannot read: the output, and what to tell the user of the source. Only a
/// conversion of this type holds the code that shows notices, so a Tool that
/// does not warn never changes.
pub type ConvertNoted = fn(&str) -> Result<Noted, String>;

/// What a conversion that waits for the browser is: the output, or why there is
/// none, some time later.
pub type Waiting = Pin<Box<dyn Future<Output = Result<String, String>>>>;

/// [`ConvertWith`] for a Tool whose conversion waits for the browser, as AES's
/// does for `crypto.subtle`: it takes the source and the value of the control,
/// owned, since what it returns outlives the call. A result that arrives after
/// a newer run, a mode switch, a reset or the Tool closing is dropped, so a
/// slow run never replaces the output of a newer one (`main`'s
/// `useStaleSafeAsync`).
pub type ConvertAsync = fn(String, String) -> Waiting;

/// What a conversion gave: the output at once, or a wait for it.
pub enum Run {
    Ready(Result<String, String>),
    Waiting(Waiting),
}

/// What converts a mode's source: a [`Convert`], a [`ConvertWith`] that is
/// handed the value of the Tool's control, or a [`ConvertAsync`] that waits.
/// The shell is one thing for all of them, so it takes the type of the
/// conversion as a parameter, and a Tool with a conversion that never waits
/// never holds the code that waits for one.
pub trait Convertible: Copy + 'static {
    /// Whether the conversion may [`Run::Waiting`]. A conversion that cannot
    /// leaves the shell code that waits for it out of the Tool's module.
    const WAITS: bool = false;

    /// Whether the conversion may give notices, which only a [`ConvertNoted`]
    /// does. A conversion that cannot leaves the code that holds them out of
    /// the Tool's module.
    const NOTES: bool = false;

    /// The output for `source`, given the value of the control (`""` for a
    /// Tool that has none).
    ///
    /// `notices` is where the conversion puts what it says of the source: the
    /// shell gives it to a [`ConvertNoted`] only, and a conversion of any
    /// other type takes none.
    fn run(self, source: &str, control: &str, notices: Option<Signal<Vec<String>>>) -> Run;

    /// Whether `other` is the same function.
    fn same(self, other: Self) -> bool;
}

impl Convertible for Convert {
    fn run(self, source: &str, _control: &str, _notices: Option<Signal<Vec<String>>>) -> Run {
        Run::Ready(self(source))
    }

    fn same(self, other: Self) -> bool {
        std::ptr::fn_addr_eq(self, other)
    }
}

impl Convertible for ConvertNoted {
    const NOTES: bool = true;

    fn run(self, source: &str, _control: &str, notices: Option<Signal<Vec<String>>>) -> Run {
        let (result, notes) = match self(source) {
            Ok(Noted { text, notices }) => (Ok(text), notices),
            Err(error) => (Err(error), Vec::new()),
        };
        if let Some(mut notices) = notices {
            notices.set(notes);
        }
        Run::Ready(result)
    }

    fn same(self, other: Self) -> bool {
        std::ptr::fn_addr_eq(self, other)
    }
}

impl Convertible for ConvertWith {
    fn run(self, source: &str, control: &str, _notices: Option<Signal<Vec<String>>>) -> Run {
        Run::Ready(self(source, control))
    }

    fn same(self, other: Self) -> bool {
        std::ptr::fn_addr_eq(self, other)
    }
}

impl Convertible for ConvertAsync {
    const WAITS: bool = true;

    fn run(self, source: &str, control: &str, _notices: Option<Signal<Vec<String>>>) -> Run {
        Run::Waiting(self(source.to_owned(), control.to_owned()))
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

/// A mode of a Tool whose conversion warns: it takes the source.
pub type NotedMode = Mode<ConvertNoted>;

/// A mode of a Tool with a control: the conversion takes the source and the
/// value of the control.
pub type ChosenMode = Mode<ConvertWith>;

/// A mode of a Tool whose conversion waits: it takes the source and the value
/// of the control, and answers later.
pub type AsyncMode = Mode<ConvertAsync>;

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
