//! [`wrap_tab`]: Tab kept inside a modal (ADR-0034 §3). A native modal
//! `<dialog>` makes the rest of the page inert, but in Chromium and in
//! `WebKit` Tab still leaves it for the browser's own controls.

use crate::events::Listener;
use crate::{ElementRef, Error};

/// Keeps Tab and Shift+Tab inside `root`, wrapping at both ends, until
/// the returned [`Listener`] is dropped. Shift+Tab on the root itself
/// goes to the last Tab stop, and with no stop inside, Tab does nothing.
///
/// A `keydown` already prevented is left alone, so a nested dialog or a code
/// editor that uses Tab wins. To win it must prevent the key in a native
/// listener on the root or below it. A Dioxus `onkeydown` handler runs
/// after this listener, so it cannot stop a wrap.
///
/// A control with Tab stops of its own, such as a date input or a media
/// player, counts as one stop, as in React's focus trap: at an end of the
/// root, Tab wraps from any part of it.
///
/// In a radio group with nothing checked, Tab and Shift+Tab reach the near
/// end of each run of its radios, whichever had focus last, where the
/// browser's own Tab would keep to that one. A radio inside a run of three
/// or more is for the arrow keys.
///
/// A Tab pressed while focus is on `<body>`, as after the focused element is
/// removed, never reaches `root`: [`wrap_fallen_tab`] hears it.
///
/// Not seen: stops inside a web component or an `<iframe>` (Tab can leave from
/// inside a frame), SVG elements, image-map areas, `<object>` and `<embed>`,
/// and scroll areas that a browser lets Tab reach by itself, which Tab skips
/// at an end. Safari, unless set to Tab to every control, passes over buttons
/// and radios, and the page cannot read that setting: with one of them at an
/// end, Tab can still leave.
pub fn wrap_tab(root: &ElementRef) -> Result<Listener, Error> {
    #[cfg(target_arch = "wasm32")]
    {
        let own = root.element().clone();
        Listener::add(root, "keydown", move |event| {
            page::on_keydown(&own, &event);
        })
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = root;
        Err(Error::Unsupported)
    }
}

/// Keeps a Tab inside `root` after the focused element is removed from it, for
/// as long as the returned [`Listener`] lives. Focus then falls to `<body>`, and
/// a Tab there never reaches [`wrap_tab`]'s listener, so the browser's own Tab
/// could leave the modal. This one listens on the document: for a Tab pressed
/// while focus is on `<body>` it puts focus on `root`, where React's focus trap
/// puts it back, and lets the wrap go on from there (Tab to the first stop,
/// Shift+Tab wrapped to the last). The modal makes the page inert, so that Tab
/// is the modal's; nested modals are not told apart (#306, item 1). Use it
/// together with [`wrap_tab`].
pub fn wrap_fallen_tab(root: &ElementRef) -> Result<Listener, Error> {
    #[cfg(target_arch = "wasm32")]
    {
        let own = root.element().clone();
        Listener::add_to(
            crate::globals::document()?.into(),
            "keydown",
            move |event| {
                page::on_fallen_keydown(&own, &event);
            },
        )
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = root;
        Err(Error::Unsupported)
    }
}

#[cfg(target_arch = "wasm32")]
mod page;

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    #[test]
    fn wrap_tab_is_unsupported_on_the_host() {
        assert!(wrap_tab(&ElementRef::host()).is_err_and(|e| e == Error::Unsupported));
    }
}

#[cfg(all(test, target_arch = "wasm32"))]
mod browser_tests;
