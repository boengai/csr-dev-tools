//! A 2D canvas of the page's own making, with the calls `main` makes on its
//! context. It is not in the page: a canvas on screen, such as the colour
//! picker's, is a later call that takes an `ElementRef`.

use crate::Error;

mod draw;
mod text;

pub use text::{TextAlign, TextBaseline};

/// A canvas and its 2D context. Like the context, it keeps its fill colour,
/// font and text placement between calls, so those take effect on the next
/// call that draws. Dropping it frees its pixels at once, not when the
/// browser next collects garbage, as `main` does with `canvas.width = 0`:
/// iOS Safari caps the memory of all canvases together.
#[derive(Debug, PartialEq)]
pub struct Canvas {
    width: u32,
    height: u32,
    #[cfg(target_arch = "wasm32")]
    element: web_sys::HtmlCanvasElement,
    #[cfg(target_arch = "wasm32")]
    context: web_sys::CanvasRenderingContext2d,
}

impl Canvas {
    /// A transparent canvas of the given size. A browser with no 2D context
    /// is [`Error::Browser`].
    pub fn new(width: u32, height: u32) -> Result<Self, Error> {
        Self::create(width, height, false)
    }

    /// As [`Canvas::new`], for a canvas that is read often with
    /// [`Canvas::read_pixels`] (`willReadFrequently`): the browser keeps its
    /// pixels where they are cheap to read.
    pub fn new_readable(width: u32, height: u32) -> Result<Self, Error> {
        Self::create(width, height, true)
    }

    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    fn create(width: u32, height: u32, readable: bool) -> Result<Self, Error> {
        #[cfg(target_arch = "wasm32")]
        {
            use wasm_bindgen::JsCast;
            use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement};

            let element: HtmlCanvasElement = crate::globals::document()?
                .create_element("canvas")
                .map_err(Error::thrown("Document.createElement"))?
                .dyn_into()
                .map_err(|_| Error::WrongElement {
                    expected: "a <canvas>",
                })?;
            element.set_width(width);
            element.set_height(height);
            // Only the first `getContext` takes the options.
            let options = js_sys::Object::new();
            js_sys::Reflect::set(&options, &"willReadFrequently".into(), &readable.into())
                .map_err(Error::thrown("Reflect.set"))?;
            let context = element
                .get_context_with_context_options("2d", &options)
                .map_err(Error::thrown("HTMLCanvasElement.getContext"))?
                .and_then(|context| context.dyn_into::<CanvasRenderingContext2d>().ok())
                .ok_or(Error::Browser {
                    call: "HTMLCanvasElement.getContext",
                    message: "no 2D context".into(),
                })?;
            Ok(Self {
                width,
                height,
                element,
                context,
            })
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = (width, height, readable);
            Err(Error::Unsupported)
        }
    }

    #[cfg(target_arch = "wasm32")]
    pub(super) fn element(&self) -> &web_sys::HtmlCanvasElement {
        &self.element
    }

    /// Only the host tests can make one, to prove each call on a canvas
    /// returns `Unsupported`.
    #[cfg(all(test, not(target_arch = "wasm32")))]
    pub(super) fn host(width: u32, height: u32) -> Self {
        Self { width, height }
    }
}

#[cfg(target_arch = "wasm32")]
impl Drop for Canvas {
    fn drop(&mut self) {
        self.element.set_width(0);
        self.element.set_height(0);
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    #[test]
    fn a_canvas_is_unsupported_on_the_host() {
        assert_eq!(Canvas::new(4, 4), Err(Error::Unsupported));
        assert_eq!(Canvas::new_readable(4, 4), Err(Error::Unsupported));
    }

    #[test]
    fn a_canvas_knows_its_size() {
        let canvas = Canvas::host(5, 3);
        assert_eq!((canvas.width(), canvas.height()), (5, 3));
    }
}
