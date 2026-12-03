//! A constructed stylesheet, for the rules a Tool generates (ADR-0034 §11):
//! `new CSSStyleSheet()` added to `document.adoptedStyleSheets`, and taken out
//! again when its handle is dropped. It is how CSS Animation Builder's
//! `@keyframes` reach the page without a `<style>` element.
//!
//! The rules are built through the CSSOM, never from text that carries a
//! value. The only text the browser parses as a rule is made here from parts
//! checked first: a name that is a plain identifier (`@keyframes <name> {}`)
//! and an offset that is a finite number from 0 to 100 (`<offset>% {}`).
//! Each value is then handed to `CSSStyleDeclaration.setProperty`, which parses
//! it as that one property's value and drops it when it is not one, so a
//! value cannot close its rule and open another. A value that carries a brace
//! or a semicolon is refused here before that, and so is one that opens a
//! comment.
//!
//! The sheet is never written with `replaceSync` and a text that holds a
//! value: `replaceSync("")` only empties it.

use std::rc::Rc;

use std::fmt;

use crate::Error;

mod validate;

use validate::{name, offset, property, value};

#[cfg(target_arch = "wasm32")]
mod browser;

/// A part the call refused before the browser saw it, for example a name that
/// is not a plain identifier. `what` says which. It is not an [`Error`], which
/// is what the browser did not do: a refused part is the caller's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Invalid {
    pub what: &'static str,
}

impl fmt::Display for Invalid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "refused {}", self.what)
    }
}

impl std::error::Error for Invalid {}

/// The most frames one `@keyframes` rule takes.
pub const MAX_FRAMES: usize = 256;
/// The most declarations one frame takes.
pub const MAX_DECLARATIONS: usize = 64;

/// A property and its value inside a frame: `opacity` and `0.5`. The value is
/// the text of one value, as `setProperty` takes it, with no `!important`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Declaration {
    property: String,
    value: String,
}

impl Declaration {
    /// A declaration of `property`, which is lowercase letters and hyphens,
    /// and `value`, which is not blank and holds no `{`, `}`, `;` or `/*`.
    pub fn new(property_name: &str, text: &str) -> Result<Self, Invalid> {
        Ok(Self {
            property: property(property_name)?,
            value: value(text)?,
        })
    }

    /// The property, as given.
    pub fn property(&self) -> &str {
        &self.property
    }

    /// The value, as given.
    pub fn value(&self) -> &str {
        &self.value
    }
}

/// One keyframe: the percentage it sits at and what is set there.
#[derive(Clone, Debug, PartialEq)]
pub struct Frame {
    offset: String,
    declarations: Vec<Declaration>,
}

impl Frame {
    /// A frame at `percent`, a finite number from 0 to 100, with at most
    /// [`MAX_DECLARATIONS`] declarations.
    pub fn new(percent: f64, declarations: Vec<Declaration>) -> Result<Self, Invalid> {
        if declarations.len() > MAX_DECLARATIONS {
            return Err(Invalid {
                what: "a frame with more declarations than the limit",
            });
        }
        Ok(Self {
            offset: offset(percent)?,
            declarations,
        })
    }

    /// The offset as the browser reads it: `50%`.
    pub fn offset(&self) -> &str {
        &self.offset
    }

    /// What the frame sets.
    pub fn declarations(&self) -> &[Declaration] {
        &self.declarations
    }

    /// The text the browser parses as this frame's rule: the offset and an
    /// empty block. No value is ever part of it.
    #[cfg(any(target_arch = "wasm32", test))]
    fn rule_text(&self) -> String {
        format!("{} {{}}", self.offset)
    }
}

/// An `@keyframes` rule: its name and its frames, in the order given.
#[derive(Clone, Debug, PartialEq)]
pub struct Keyframes {
    name: String,
    frames: Vec<Frame>,
}

impl Keyframes {
    /// A rule named `name`, which is a plain identifier (an ASCII letter or `_`
    /// first, then letters, digits, `_` and `-`; a CSS-wide keyword, `none` and
    /// `default` are not names), with at most [`MAX_FRAMES`] frames.
    pub fn new(rule_name: &str, frames: Vec<Frame>) -> Result<Self, Invalid> {
        if frames.len() > MAX_FRAMES {
            return Err(Invalid {
                what: "a keyframes rule with more frames than the limit",
            });
        }
        Ok(Self {
            name: name(rule_name)?,
            frames,
        })
    }

    /// The rule's name, as given.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The frames, in the order given.
    pub fn frames(&self) -> &[Frame] {
        &self.frames
    }

    /// The text the browser parses as this rule: the name and an empty block.
    #[cfg(any(target_arch = "wasm32", test))]
    fn rule_text(&self) -> String {
        format!("@keyframes {} {{}}", self.name)
    }
}

/// A constructed stylesheet that the document has adopted. Dropping the last
/// clone of the handle takes it out of the document again. A Tool holds one
/// for as long as it is open.
///
/// ```ignore
/// let sheet = use_hook(|| Stylesheet::adopt().ok());
/// if let Some(sheet) = &sheet {
///     let frame = Frame::new(50.0, vec![Declaration::new("opacity", "0.5")?])?;
///     sheet.set_keyframes(&[Keyframes::new("spin", vec![frame])?])?;
/// }
/// ```
#[derive(Clone, Debug)]
pub struct Stylesheet {
    #[cfg(target_arch = "wasm32")]
    adopted: Rc<browser::Adopted>,
    #[cfg(not(target_arch = "wasm32"))]
    host: Rc<()>,
}

impl PartialEq for Stylesheet {
    fn eq(&self, other: &Self) -> bool {
        #[cfg(target_arch = "wasm32")]
        {
            Rc::ptr_eq(&self.adopted, &other.adopted)
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            Rc::ptr_eq(&self.host, &other.host)
        }
    }
}

impl Stylesheet {
    /// Creates an empty stylesheet and adopts it. A browser with no
    /// constructable stylesheets or no `adoptedStyleSheets`, and the host, is
    /// [`Error::Unsupported`].
    pub fn adopt() -> Result<Self, Error> {
        #[cfg(target_arch = "wasm32")]
        {
            Ok(Self {
                adopted: Rc::new(browser::Adopted::adopt()?),
            })
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            Err(Error::Unsupported)
        }
    }

    /// Replaces every rule of the sheet with these `@keyframes` rules. The
    /// sheet is empty again when this fails part-way, so it never holds half
    /// of what was asked.
    pub fn set_keyframes(&self, rules: &[Keyframes]) -> Result<(), Error> {
        #[cfg(target_arch = "wasm32")]
        {
            self.adopted.set_keyframes(rules)
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = rules;
            Err(Error::Unsupported)
        }
    }

    /// Only the host tests can make one, to prove each call returns
    /// `Unsupported`.
    #[cfg(all(test, not(target_arch = "wasm32")))]
    fn host() -> Self {
        Self { host: Rc::new(()) }
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests;
