//! A popup in the top layer, and its place under an anchor (ADR-0034 §4 and
//! §7). The select's list is the first; the dropdown menu is the next.
//!
//! [`show`] is `showPopover()` on a `popover="manual"` element. [`place_under`]
//! sets `left` and `top` on the popup, as inline style, and a `--trigger-width`
//! variable that holds the anchor's width. The popup is `position: fixed`, so
//! both are viewport pixels. A popup in the top layer is placed from the
//! viewport whatever its ancestors do, so one inside a transformed `<dialog>`
//! is placed as any other.
//!
//! Nothing here closes a popup: the owner unmounts it, and an unmounted
//! element leaves the top layer.

#[cfg(any(target_arch = "wasm32", test))]
mod placement;

use crate::{ElementRef, Error};

/// The side of the anchor a popup opened on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    /// Under the anchor: where it goes when it fits.
    Bottom,
    /// Above the anchor, because there was not room below.
    Top,
}

/// Where [`show`] left the popup.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shown {
    /// In the top layer: [`place_under`] places it from the viewport.
    TopLayer,
    /// In the page where it was drawn, because the browser has no `popover`
    /// (ADR-0034 §7). Its ancestors may clip or move it, so it is not
    /// placed: the caller leaves it where its own CSS puts it.
    InPlace,
}

/// Shows the `popover="manual"` element in the top layer. In a browser with
/// no `popover` it does nothing and returns [`Shown::InPlace`]: the element
/// is then in the page like any other, as ADR-0034 §7 allows.
pub fn show(popover: &ElementRef) -> Result<Shown, Error> {
    #[cfg(target_arch = "wasm32")]
    {
        use wasm_bindgen::JsCast;
        let element: &web_sys::HtmlElement =
            popover.element().dyn_ref().ok_or(Error::WrongElement {
                expected: "an HTML element",
            })?;
        let supported = js_sys::Reflect::has(element, &"showPopover".into()).unwrap_or(false);
        if !supported {
            return Ok(Shown::InPlace);
        }
        // Showing an element that is already showing throws, and so does one
        // without the `popover` attribute: say which it was.
        element
            .show_popover()
            .map_err(Error::thrown("HTMLElement.showPopover"))?;
        // A `beforetoggle` listener may cancel the opening, which `showPopover` does not report.
        if !element.matches(":popover-open").unwrap_or(false) {
            return Err(Error::Browser {
                call: "HTMLElement.showPopover",
                message: "the popover stayed hidden".to_owned(),
            });
        }
        Ok(Shown::TopLayer)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = popover;
        Err(Error::Unsupported)
    }
}

/// Puts `popup` under `anchor` (see [`Side`] for when it goes above), on the
/// anchor's left edge, as wide as the anchor if its CSS says
/// `width: var(--trigger-width)`. The popup has to be showing in the top layer
/// ([`Shown::TopLayer`]): a hidden element has no size to place, and one in the
/// page may sit inside a transformed ancestor, which would read the viewport
/// pixels as offsets of its own.
pub fn place_under(popup: &ElementRef, anchor: &ElementRef) -> Result<Side, Error> {
    #[cfg(target_arch = "wasm32")]
    {
        use self::placement::{Rect, place};
        use wasm_bindgen::JsCast;
        let popup: &web_sys::HtmlElement =
            popup.element().dyn_ref().ok_or(Error::WrongElement {
                expected: "an HTML element",
            })?;
        let anchor_box = anchor.element().get_bounding_client_rect();
        let style = popup.style();
        // The width comes from the variable, so it is set before the popup is measured.
        set(
            &style,
            "--trigger-width",
            &format!("{}px", anchor_box.width()),
        )?;
        let root = crate::globals::document()?
            .document_element()
            .ok_or(Error::Unsupported)?;
        let placed = place(
            Rect {
                left: anchor_box.left(),
                top: anchor_box.top(),
                height: anchor_box.height(),
            },
            // The layout size, which a popup's entry transform does not change.
            (
                f64::from(popup.offset_width()),
                f64::from(popup.offset_height()),
            ),
            (
                f64::from(root.client_width()),
                f64::from(root.client_height()),
            ),
        );
        set(&style, "left", &format!("{}px", placed.left))?;
        set(&style, "top", &format!("{}px", placed.top))?;
        Ok(placed.side)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (popup, anchor);
        Err(Error::Unsupported)
    }
}

#[cfg(target_arch = "wasm32")]
fn set(style: &web_sys::CssStyleDeclaration, property: &str, value: &str) -> Result<(), Error> {
    style
        .set_property(property, value)
        .map_err(Error::thrown("CSSStyleDeclaration.setProperty"))
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    #[test]
    fn every_call_is_unsupported_on_the_host() {
        let element = ElementRef::host();
        assert_eq!(show(&element), Err(Error::Unsupported));
        assert_eq!(place_under(&element, &element), Err(Error::Unsupported));
    }
}
