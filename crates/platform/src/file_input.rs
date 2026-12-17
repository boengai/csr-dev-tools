//! A file input's picker, as `main`'s `UploadInput` drives it: a visible
//! button opens a hidden `<input type="file">`, and the input is emptied after
//! a pick so choosing the same file again fires `change` again. A Dioxus event
//! gives neither.

use crate::{ElementRef, Error};

/// Opens the file picker of an `<input type="file">` (`HTMLElement.click()`).
/// The browser opens it only for a user's click or key press, so call this from
/// the handler of one. An element that is not an `<input type="file">` is
/// [`Error::WrongElement`].
pub fn open(input: &ElementRef) -> Result<(), Error> {
    #[cfg(target_arch = "wasm32")]
    {
        file_input(input)?.click();
        Ok(())
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = input;
        Err(Error::Unsupported)
    }
}

/// Empties an `<input type="file">` (`value = ""`), so that picking the file it
/// held fires `change` again. The files it held are not touched: ones already
/// read from it stay readable. An element that is not an `<input type="file">` is
/// [`Error::WrongElement`].
pub fn clear(input: &ElementRef) -> Result<(), Error> {
    #[cfg(target_arch = "wasm32")]
    {
        file_input(input)?.set_value("");
        Ok(())
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = input;
        Err(Error::Unsupported)
    }
}

#[cfg(target_arch = "wasm32")]
fn file_input(element: &ElementRef) -> Result<&web_sys::HtmlInputElement, Error> {
    use wasm_bindgen::JsCast;
    element
        .element()
        .dyn_ref::<web_sys::HtmlInputElement>()
        .filter(|input| input.type_() == "file")
        .ok_or(Error::WrongElement {
            expected: "an <input type=\"file\">",
        })
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    #[test]
    fn opening_is_unsupported_on_the_host() {
        assert_eq!(open(&ElementRef::host()), Err(Error::Unsupported));
    }

    #[test]
    fn clearing_is_unsupported_on_the_host() {
        assert_eq!(clear(&ElementRef::host()), Err(Error::Unsupported));
    }
}
