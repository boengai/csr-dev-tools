//! What a Generator Tool hands its shell.

use std::future::Future;
use std::pin::Pin;
use std::rc::Rc;

use dioxus::prelude::*;
use registry::StorageKey;
use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::components::field_list::Field;

/// A Tool's options, `main`'s `initial` and its `O`: what the shell saves
/// under the Tool's key and hands back to the Tool to draw and to generate
/// from. Its `Default` is `initial`, and its fields are declared in the order
/// `main` saves them (ADR-0032 decision 5).
pub trait Options: Clone + Default + PartialEq + Serialize + DeserializeOwned + 'static {}

impl<T: Clone + Default + PartialEq + Serialize + DeserializeOwned + 'static> Options for T {}

/// A change to the options, `main`'s partial: it is run on the options in use
/// when the shell gets it, not on the ones that were drawn, so two changes made
/// before a redraw both hold.
pub type Edit<O> = Box<dyn FnOnce(&mut O)>;

/// Draws the options, `main`'s `renderOptions`. It is given the options now,
/// and a setter that takes an [`Edit`] of them: the shell saves the result and
/// generates again at once (`main`'s `setOptions`). A Tool that keeps a
/// reducer sets `Box::new(move |options| *options = reduced(options, action))`.
pub type DrawOptions<O> = fn(&O, Callback<Edit<O>>) -> Element;

/// [`DrawOptions`] for a Tool that types an option, `main`'s `renderOptions`
/// with both `setOptions` and `setOptionsDebounced`. The first setter saves
/// and generates at once. The second keeps what was typed in the options at
/// once, and waits for a pause in the typing to save them and generate: a
/// change made in the meantime, to either, takes the pause's work with it.
pub type DrawTypedOptions<O> = fn(&O, Callback<Edit<O>>, Callback<Edit<O>>) -> Element;

/// A function a Tool hands its shell, told from another by its address.
pub trait Draw: Copy + 'static {
    /// Whether `other` is the same function.
    fn is(self, other: Self) -> bool;
}

impl<O: Options> Draw for DrawOptions<O> {
    fn is(self, other: Self) -> bool {
        std::ptr::fn_addr_eq(self, other)
    }
}

impl<O: Options> Draw for DrawTypedOptions<O> {
    fn is(self, other: Self) -> bool {
        std::ptr::fn_addr_eq(self, other)
    }
}

/// The values for options, or why there are none. The reason shows in the
/// status slot, never in a toast.
pub type Generate<O> = fn(&O) -> Result<Vec<String>, String>;

impl<O: Options> Draw for Generate<O> {
    fn is(self, other: Self) -> bool {
        std::ptr::fn_addr_eq(self, other)
    }
}

/// What a conversion that waits for the browser gives: the output for options,
/// or why there is none, some time later.
pub type Making<T> = Pin<Box<dyn Future<Output = Result<T, String>>>>;

/// A `list` output, `main`'s `kind: 'list'`: one value to a row. Its label
/// holds a Copy for all of them, and each row has its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ListOutput {
    /// Names the output ("Passwords"). A Copy for all the rows is named for it.
    pub label: &'static str,
    /// Names a row's Copy, with the row's place after it ("password" is
    /// "password 1").
    pub item_label: &'static str,
    /// The empty state, phrased as an instruction.
    pub placeholder: &'static str,
}

/// What a Generator Tool hands its shell, for a `random` run: `G` is how it
/// generates and `Out` how that is drawn. The default is a `list` output that
/// is made at once: Password and UUID. See [`FilesProps`].
#[derive(Clone)]
pub struct GeneratorProps<O: Options, G = Generate<O>, Out = ListOutput> {
    pub title: String,
    pub description: Option<String>,
    /// The tile's button that opens the Tool.
    pub trigger_label: &'static str,
    /// Where the options are saved, `main`'s `storageKey`. The output never is.
    pub storage_key: StorageKey,
    pub options: DrawOptions<O>,
    pub generate: G,
    /// The label of the button under the options, which runs `generate` again.
    pub generate_label: &'static str,
    pub output: Out,
}

/// Two Tools never share a `generate`, so its address tells them apart.
impl<O: Options, G: Draw, Out: PartialEq> PartialEq for GeneratorProps<O, G, Out> {
    fn eq(&self, other: &Self) -> bool {
        self.generate.is(other.generate)
            && std::ptr::fn_addr_eq(self.options, other.options)
            && self.storage_key == other.storage_key
            && self.output == other.output
            && (&self.title, &self.description, self.trigger_label)
                == (&other.title, &other.description, other.trigger_label)
            && self.generate_label == other.generate_label
    }
}

/// A `text` output, `main`'s `kind: 'text'`: one value, with a Copy in its
/// label named for it ("Copy Lorem ipsum to clipboard").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TextOutput {
    /// Names the output ("Lorem ipsum"), and its Copy.
    pub label: &'static str,
    /// The empty state, phrased as an instruction.
    pub placeholder: &'static str,
}

/// The text for options, or why there is none. The reason shows in the status
/// slot, never in a toast.
pub type GenerateText<O> = fn(&O) -> Result<String, String>;

/// What a Generator Tool hands its shell, for a `live` run: the same options
/// always give the same output, so it runs when the dialog opens and on every
/// option change, and there is no button or key (`main`'s `run: { mode:
/// 'live' }`). `T` is what the Tool makes and `Out` how it is drawn: see
/// [`LiveTextProps`] and [`LiveFieldsProps`]. `D` is how it draws its options:
/// with the one setter, or with the typed one too ([`LiveTypedTextProps`]).
#[derive(Clone)]
pub struct LiveProps<O: Options, T, Out, D: Draw = DrawOptions<O>> {
    pub title: String,
    pub description: Option<String>,
    /// The tile's button that opens the Tool.
    pub trigger_label: &'static str,
    /// Where the options are saved, `main`'s `storageKey`. The output never is.
    pub storage_key: StorageKey,
    pub options: D,
    /// The output for options, or why there is none. The reason shows in the
    /// status slot, never in a toast.
    pub generate: fn(&O) -> Result<T, String>,
    pub output: Out,
}

/// A `live` run with a `text` output: Lorem Ipsum.
pub type LiveTextProps<O> = LiveProps<O, String, TextOutput>;

/// A `live` run with a `text` output and an option that is typed: Markdown
/// Table.
pub type LiveTypedTextProps<O> = LiveProps<O, String, TextOutput, DrawTypedOptions<O>>;

/// A `live` run with a `fields` output: Crontab.
pub type LiveFieldsProps<O> = LiveProps<O, Rc<[Field]>, FieldsOutput>;

/// A `live` run with a `swatches` output and an option that is typed: Color
/// Palette.
pub type LiveTypedSwatchesProps<O> = LiveProps<O, Swatches, SwatchesOutput, DrawTypedOptions<O>>;

/// Two Tools never share a `generate`, so its address tells them apart.
impl<O: Options, T, Out: PartialEq, D: Draw> PartialEq for LiveProps<O, T, Out, D> {
    fn eq(&self, other: &Self) -> bool {
        self.title == other.title
            && self.description == other.description
            && self.trigger_label == other.trigger_label
            && self.storage_key == other.storage_key
            && self.output == other.output
            && self.options.is(other.options)
            && std::ptr::fn_addr_eq(self.generate, other.generate)
    }
}

/// A `fields` output, `main`'s `kind: 'fields'`: label/value rows, a Copy on
/// each unless the Tool's row opts out of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FieldsOutput {
    /// Names the region ("Cron expression"). It is not drawn.
    pub label: &'static str,
    /// The empty state, phrased as an instruction.
    pub placeholder: &'static str,
}

/// One swatch of a `swatches` output, `main`'s `GeneratorSwatch`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Swatch {
    /// The colour it is filled with, as CSS reads it ("#3b82f6").
    pub color: String,
    /// What pressing it copies, and what its Copy is named for.
    pub value: String,
    /// What it says, shown while the swatch is hovered or focused.
    pub details: Vec<String>,
}

/// What a Tool makes for a `swatches` output, `main`'s `GeneratorSwatches`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Swatches {
    /// What the label's Copy takes: the whole palette, as text.
    pub copy_all: String,
    pub swatches: Vec<Swatch>,
}

/// A `swatches` output, `main`'s `kind: 'swatches'`: a Copy all in the label,
/// and a grid of swatches that each copy their own value when pressed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SwatchesOutput {
    /// Names the output ("Palette").
    pub label: &'static str,
    /// Names the label's Copy ("palette as CSS" is "Copy palette as CSS to
    /// clipboard").
    pub copy_all_label: &'static str,
    /// Names a swatch's Copy, with its value after it ("color" is "Copy color
    /// #3b82f6 to clipboard").
    pub item_label: &'static str,
    /// The empty state, phrased as an instruction.
    pub placeholder: &'static str,
}
