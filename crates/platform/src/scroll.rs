//! Scrolling an element into view, as `main`'s `useKeyboardListNav` does for
//! the highlighted option of a list that keeps focus in its input.

use crate::{ElementRef, Error};

/// `element.scrollIntoView({ block: 'nearest' })`: scrolls the nearest
/// scrollable ancestors by the least that brings the element into view, and
/// not at all when it already is.
pub fn into_view_nearest(element: &ElementRef) -> Result<(), Error> {
    #[cfg(target_arch = "wasm32")]
    {
        use js_sys::{Function, Object, Reflect};
        use wasm_bindgen::JsCast;
        let options = Object::new();
        Reflect::set(&options, &"block".into(), &"nearest".into())
            .map_err(Error::thrown("Reflect.set"))?;
        let target = element.element();
        let scroll: Function = Reflect::get(target, &"scrollIntoView".into())
            .map_err(Error::thrown("Reflect.get"))?
            .dyn_into()
            .map_err(|_| Error::Unsupported)?;
        scroll
            .call1(target, &options)
            .map(drop)
            .map_err(Error::thrown("scrollIntoView"))
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = element;
        Err(Error::Unsupported)
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    #[test]
    fn scrolling_is_unsupported_on_the_host() {
        assert_eq!(
            into_view_nearest(&ElementRef::host()),
            Err(Error::Unsupported)
        );
    }
}
