//! A shadow root on an element of the page, for content the page does not own:
//! the markup a Tool shows (ADR-0034 §11). The markup is written into the root,
//! so a `<style>` in it styles that root and nothing else, and the page's own
//! rules do not reach it. The one stylesheet the root needs for itself is
//! adopted through `adoptedStyleSheets`, not written as a `<style>` element.
//!
//! The root is open (`attachShadow({ mode: 'open' })`), so a browser test can
//! look inside it. Dioxus never manages what is in it: the host element has no
//! children of its own in the virtual DOM.
//!
//! [`Shadow::set_html`] writes `innerHTML` of the root. It is as dangerous as
//! any other write of HTML, and so it takes text the caller has already
//! sanitised. `ui` is the one caller, and takes only `SanitizedMarkup`.

use std::rc::Rc;

use crate::{ElementRef, Error};

#[cfg(target_arch = "wasm32")]
mod browser;

/// The host has no browser: no root can be attached or written.
#[cfg(not(target_arch = "wasm32"))]
mod browser {
    use crate::{ElementRef, Error};

    #[derive(Debug)]
    pub(super) struct Root(pub(super) ());

    impl Root {
        pub(super) fn attach(_host: &ElementRef, _rules: &str) -> Result<Self, Error> {
            Err(Error::Unsupported)
        }

        pub(super) fn set_html(&self, _html: &str) -> Result<(), Error> {
            let Self(()) = self;
            Err(Error::Unsupported)
        }
    }
}

/// A shadow root attached to an element, and the stylesheet it adopted. Clones
/// are the same root.
#[derive(Clone, Debug)]
pub struct Shadow {
    root: Rc<browser::Root>,
}

impl PartialEq for Shadow {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.root, &other.root)
    }
}

impl Shadow {
    /// Attaches an open shadow root to `host`, or takes the one it already has,
    /// and has it adopt a constructed stylesheet made of `rules`, in place of any
    /// it adopted before: the root is the caller's own, for one pane. `rules` is
    /// text that is part of the program and holds no value from the user, which
    /// is why it is `'static`.
    ///
    /// A browser with no constructable stylesheets, and the host, is
    /// [`Error::Unsupported`]. An element that cannot have a shadow root is
    /// [`Error::Browser`].
    ///
    /// ```ignore
    /// // `host` comes from an `onmounted` of an element with no children.
    /// let shadow = Shadow::attach(&host, ":where(svg) { max-width: 100% }")?;
    /// shadow.set_html(sanitised)?;
    /// ```
    pub fn attach(host: &ElementRef, rules: &'static str) -> Result<Self, Error> {
        browser::Root::attach(host, rules).map(|root| Self {
            root: Rc::new(root),
        })
    }

    /// Replaces what the root holds with `html`, which the caller has
    /// sanitised. Empty text empties the root.
    pub fn set_html(&self, html: &str) -> Result<(), Error> {
        self.root.set_html(html)
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    impl Shadow {
        fn of_nothing() -> Self {
            Self {
                root: Rc::new(browser::Root(())),
            }
        }
    }

    #[test]
    fn every_call_is_unsupported_on_the_host() {
        assert_eq!(
            Shadow::attach(&ElementRef::host(), ":host { display: block }"),
            Err(Error::Unsupported)
        );
        assert_eq!(
            Shadow::of_nothing().set_html("<b>x</b>"),
            Err(Error::Unsupported)
        );
    }

    #[test]
    fn a_handle_equals_only_itself_and_its_clones() {
        let shadow = Shadow::of_nothing();
        assert_eq!(shadow, shadow.clone());
        assert_ne!(shadow, Shadow::of_nothing());
    }
}
