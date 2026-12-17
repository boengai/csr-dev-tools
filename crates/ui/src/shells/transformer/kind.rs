//! The output kinds, `main`'s `outputKind`: what a Tool's `compute` returns
//! and how the output is drawn.
//!
//! A Tool names one kind, through the props it builds, and its module holds
//! that kind's output and no other (each Tool's module has a byte ceiling).
//! The shell reaches an output only through a function pointer, and the one
//! kind a Tool never names is not reachable from it. Anything that matched on
//! all the kinds would put every one of them in every module.
//!
//! The shell keeps every kind's output as rows. A `text` output is one row:
//! its text, with no label.

use std::rc::Rc;

use std::marker::PhantomData;

use dioxus::prelude::Element;

use super::image::{TransformerImage, image_output, image_with_text_output};
use super::keyed::pair;
use super::markup::{light_markup_output, markup_output, svg_output};
use super::output::{fields_output, text_output};
use crate::components::field_list::Field;
use crate::text::trim_js;

/// A Tool's `compute`, of the kind its props name.
#[derive(Clone, Copy)]
pub enum Compute {
    Fields(fn(&str) -> Result<Vec<Field>, String>),
    Text(fn(&str) -> Result<String, String>),
    /// An `image` output: the image, in the rows the shell keeps for it.
    Image(fn(&str) -> Result<TransformerImage, String>),
    /// An `image` output of a Tool with a controls row: `compute` takes the
    /// source and what the row holds.
    ChosenImage(fn(&str, &str) -> Result<TransformerImage, String>),
    /// A `text` output of a Tool with a choice: `compute` takes the source
    /// and the option chosen.
    Chosen(fn(&str, &str) -> Result<String, String>),
    /// A `fields` output of a Tool with a choice: `compute` takes the source
    /// and the option chosen.
    ChosenFields(fn(&str, &str) -> Result<Vec<Field>, String>),
    /// A `text` output of a Tool with a key and a pair of choices: `compute`
    /// takes the source, the key and the two options chosen.
    Keyed(fn(&str, &str, [&str; 2]) -> Result<String, String>),
    /// A `text` output of a Tool with a second input, held as the choice:
    /// `compute` takes the source and the second input, and is run only while
    /// neither is blank.
    Second(fn(&str, &str) -> Result<String, String>),
}

impl Compute {
    /// What `compute` makes of a source that is not blank, or why there is
    /// none. `choice` is what is chosen, and `""` for a Tool with no choice.
    /// `key` is the key typed, and a Tool that has one is not run while it is
    /// empty: that is the empty state, not an error. The output is shared, so
    /// reading it, as the shell does on every keystroke, copies none of it.
    pub(super) fn run(self, source: &str, choice: &str, key: &str) -> Result<Rc<[Field]>, String> {
        let waiting = match self {
            Self::Keyed(_) => key.is_empty(),
            Self::Second(_) => trim_js(choice).is_empty(),
            _ => false,
        };
        if trim_js(source).is_empty() || waiting {
            return Ok(Rc::from([]));
        }
        match self {
            Self::Fields(compute) => compute(source).map(Rc::from),
            Self::Text(compute) => compute(source).map(|text| Rc::from([Field::new("", text)])),
            Self::Image(compute) => compute(source).map(TransformerImage::into_rows),
            Self::ChosenImage(compute) => compute(source, choice).map(TransformerImage::into_rows),
            Self::Chosen(compute) => {
                compute(source, choice).map(|text| Rc::from([Field::new("", text)]))
            }
            Self::ChosenFields(compute) => compute(source, choice).map(Rc::from),
            Self::Second(compute) => {
                compute(source, choice).map(|text| Rc::from([Field::new("", text)]))
            }
            Self::Keyed(compute) => {
                compute(source, key, pair(choice)).map(|text| Rc::from([Field::new("", text)]))
            }
        }
    }
}

/// Two Tools never share a `compute`, so its address tells them apart.
impl PartialEq for Compute {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Fields(a), Self::Fields(b)) => std::ptr::fn_addr_eq(*a, *b),
            (Self::Text(a), Self::Text(b)) => std::ptr::fn_addr_eq(*a, *b),
            (Self::Image(a), Self::Image(b)) => std::ptr::fn_addr_eq(*a, *b),
            (Self::ChosenImage(a), Self::ChosenImage(b)) => std::ptr::fn_addr_eq(*a, *b),
            (Self::Chosen(a), Self::Chosen(b)) => std::ptr::fn_addr_eq(*a, *b),
            (Self::ChosenFields(a), Self::ChosenFields(b)) => std::ptr::fn_addr_eq(*a, *b),
            (Self::Keyed(a), Self::Keyed(b)) => std::ptr::fn_addr_eq(*a, *b),
            (Self::Second(a), Self::Second(b)) => std::ptr::fn_addr_eq(*a, *b),
            _ => false,
        }
    }
}

/// Draws the output region: its label, its placeholder, and the rows.
pub type Draw = fn(&str, &str, &Rc<[Field]>) -> Element;

/// An output kind of the transformer shell. Each is a marker that
/// [`TransformerProps`](super::TransformerProps) is generic over.
pub trait Kind: sealed::Sealed + 'static {
    /// A Tool's `compute`.
    type Compute: Copy + 'static;

    #[doc(hidden)]
    const DRAW: Draw;

    #[doc(hidden)]
    fn compute(compute: Self::Compute) -> Compute;
}

/// `main`'s `outputKind: 'fields'`: label/value rows, each with a Copy.
pub struct Fields;

/// `main`'s `outputKind: 'text'`, its default: a block of text with a Copy in
/// its label.
pub struct Text;

impl Kind for Fields {
    type Compute = fn(&str) -> Result<Vec<Field>, String>;

    const DRAW: Draw = fields_output;

    fn compute(compute: Self::Compute) -> Compute {
        Compute::Fields(compute)
    }
}

impl Kind for Text {
    type Compute = fn(&str) -> Result<String, String>;

    const DRAW: Draw = text_output;

    fn compute(compute: Self::Compute) -> Compute {
        Compute::Text(compute)
    }
}

/// `main`'s `outputKind: 'markup'`: HTML or SVG, sanitised by the shell through
/// the `DOMPurify` bridge and drawn on a dark pane. Its `compute` returns the
/// markup as it is, unsanitised: what is shown and copied is what the bridge
/// made of it, and nothing else reaches the page as markup.
pub struct Markup;

/// `main`'s `outputKind: 'markup'` with `markupBackground: 'light'`: the same
/// output on a white pane, for SVG drawn in dark ink.
pub struct LightMarkup;

/// `main`'s `outputKind: 'markup'` for SVG Viewer: a white pane over SVG, which
/// the shell sanitises as SVG only before the markup pass, with a Download.
/// Its `compute` returns the SVG as it is.
pub struct Svg;

impl Kind for Svg {
    type Compute = fn(&str) -> Result<String, String>;

    const DRAW: Draw = svg_output;

    fn compute(compute: Self::Compute) -> Compute {
        Compute::Text(compute)
    }
}

impl Kind for Markup {
    type Compute = fn(&str) -> Result<String, String>;

    const DRAW: Draw = markup_output;

    fn compute(compute: Self::Compute) -> Compute {
        Compute::Text(compute)
    }
}

impl Kind for LightMarkup {
    type Compute = fn(&str) -> Result<String, String>;

    const DRAW: Draw = light_markup_output;

    fn compute(compute: Self::Compute) -> Compute {
        Compute::Text(compute)
    }
}

/// `main`'s `outputKind: 'image'`: a preview with a Download under it. Its
/// `compute` returns a [`TransformerImage`].
pub struct Image;

/// What an image's text form is called, `main`'s `imageCopyLabel`: the name of
/// the Copy that takes it ("SVG", for a QR code), so that its button is named
/// "Copy SVG to clipboard", empty state included. Implement it on a type of
/// your own for [`ImageWithText`].
pub trait TextForm: 'static {
    const LABEL: &'static str;
}

/// `main`'s `outputKind: 'image'` with an `imageCopyLabel`: for an image that
/// also has a text form, which `compute` returns as
/// [`TransformerImage::with_copy`]. Copy and Download, as an icon, both sit in the
/// label, and nothing sits under the preview. `F` names the text form.
pub struct ImageWithText<F: TextForm>(PhantomData<F>);

impl Kind for Image {
    type Compute = fn(&str) -> Result<TransformerImage, String>;

    const DRAW: Draw = image_output;

    fn compute(compute: Self::Compute) -> Compute {
        Compute::Image(compute)
    }
}

impl<F: TextForm> Kind for ImageWithText<F> {
    type Compute = fn(&str) -> Result<TransformerImage, String>;

    const DRAW: Draw = image_with_text_output::<F>;

    fn compute(compute: Self::Compute) -> Compute {
        Compute::Image(compute)
    }
}

/// An output kind that is an image, which a Tool with an
/// [`Adjust`](super::Adjust) row names.
pub trait ImageKind: Kind {}

impl ImageKind for Image {}
impl<F: TextForm> ImageKind for ImageWithText<F> {}

mod sealed {
    pub trait Sealed {}
    impl Sealed for super::Fields {}
    impl Sealed for super::Text {}
    impl Sealed for super::Markup {}
    impl Sealed for super::LightMarkup {}
    impl Sealed for super::Svg {}
    impl Sealed for super::Image {}
    impl<F: super::TextForm> Sealed for super::ImageWithText<F> {}
}
