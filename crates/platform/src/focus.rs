//! Moving focus, keeping Tab inside a modal, and returning focus to where it
//! was before the modal opened (ADR-0034 §3, folding in `useReturnFocus`
//! from `main`).

use crate::{ElementRef, Error};

#[cfg(any(target_arch = "wasm32", test))]
mod tab_order;
mod tab_wrap;

pub use tab_wrap::{wrap_fallen_tab, wrap_tab};

/// Focuses the element without scrolling it into view.
pub fn focus(element: &ElementRef) -> Result<(), Error> {
    #[cfg(target_arch = "wasm32")]
    {
        use wasm_bindgen::JsCast;
        let element: &web_sys::HtmlElement =
            element.element().dyn_ref().ok_or(Error::WrongElement {
                expected: "an HTML element",
            })?;
        focus_without_scroll(element)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = element;
        Err(Error::Unsupported)
    }
}

/// The element that had focus when a modal opened, to give focus back to
/// when it closes.
pub struct FocusReturn {
    #[cfg(target_arch = "wasm32")]
    element: Option<web_sys::HtmlElement>,
    #[cfg(not(target_arch = "wasm32"))]
    _host: (),
}

impl FocusReturn {
    /// Remembers the focused element. Nothing is remembered when focus is
    /// on `<body>` or on an element that is not HTML, as on `main`.
    ///
    /// Call it before `show_modal`, while focus is still on the opener.
    /// Unlike `useReturnFocus`, it does not skip an element inside the
    /// dialog, because the dialog does not exist yet.
    pub fn remember() -> Result<Self, Error> {
        #[cfg(target_arch = "wasm32")]
        {
            use wasm_bindgen::JsCast;
            let document = crate::globals::document()?;
            let element = document
                .active_element()
                .and_then(|active| active.dyn_into::<web_sys::HtmlElement>().ok())
                .filter(|active| document.body().as_ref() != Some(active));
            Ok(Self { element })
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            Err(Error::Unsupported)
        }
    }

    /// Focuses the remembered element again, without scrolling, if it is
    /// still in the document. Otherwise focus stays where it is.
    pub fn restore(self) -> Result<(), Error> {
        #[cfg(target_arch = "wasm32")]
        {
            match self.element {
                Some(element) if element.is_connected() => focus_without_scroll(&element),
                _ => Ok(()),
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            Err(Error::Unsupported)
        }
    }
}

#[cfg(target_arch = "wasm32")]
fn focus_without_scroll(element: &web_sys::HtmlElement) -> Result<(), Error> {
    let options = web_sys::FocusOptions::new();
    options.set_prevent_scroll(true);
    element
        .focus_with_options(&options)
        .map_err(Error::thrown("HTMLElement.focus"))
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    #[test]
    fn focus_calls_are_unsupported_on_the_host() {
        assert_eq!(focus(&ElementRef::host()), Err(Error::Unsupported));
        assert!(FocusReturn::remember().is_err_and(|e| e == Error::Unsupported));
        assert_eq!(FocusReturn { _host: () }.restore(), Err(Error::Unsupported));
    }
}
