//! Text on a canvas.

use super::Canvas;
use crate::Error;

/// `textAlign`: which side of `x` the text is drawn on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextAlign {
    Left,
    Center,
    Right,
}

impl TextAlign {
    #[cfg(any(target_arch = "wasm32", test))]
    fn keyword(self) -> &'static str {
        match self {
            Self::Left => "left",
            Self::Center => "center",
            Self::Right => "right",
        }
    }
}

/// `textBaseline`: where `y` falls on the text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextBaseline {
    Top,
    Middle,
    Alphabetic,
    Bottom,
}

impl TextBaseline {
    #[cfg(any(target_arch = "wasm32", test))]
    fn keyword(self) -> &'static str {
        match self {
            Self::Top => "top",
            Self::Middle => "middle",
            Self::Alphabetic => "alphabetic",
            Self::Bottom => "bottom",
        }
    }
}

/// Text: `font`, `textAlign`, `textBaseline`, `measureText` and `fillText`.
impl Canvas {
    /// Sets `font` to a CSS font, such as `bold 24px sans-serif`. The
    /// browser keeps the old one if it cannot parse this one.
    pub fn set_font(&self, css_font: &str) -> Result<(), Error> {
        #[cfg(target_arch = "wasm32")]
        {
            self.context.set_font(css_font);
            Ok(())
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = css_font;
            Err(Error::Unsupported)
        }
    }

    pub fn set_text_align(&self, align: TextAlign) -> Result<(), Error> {
        #[cfg(target_arch = "wasm32")]
        {
            self.context.set_text_align(align.keyword());
            Ok(())
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = align;
            Err(Error::Unsupported)
        }
    }

    pub fn set_text_baseline(&self, baseline: TextBaseline) -> Result<(), Error> {
        #[cfg(target_arch = "wasm32")]
        {
            self.context.set_text_baseline(baseline.keyword());
            Ok(())
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = baseline;
            Err(Error::Unsupported)
        }
    }

    /// The width in pixels `text` takes in the current font.
    pub fn measure_text(&self, text: &str) -> Result<f64, Error> {
        #[cfg(target_arch = "wasm32")]
        {
            self.context
                .measure_text(text)
                .map(|metrics| metrics.width())
                .map_err(Error::thrown("CanvasRenderingContext2D.measureText"))
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = text;
            Err(Error::Unsupported)
        }
    }

    /// Fills `text` with the current fill colour, font and placement, at
    /// `x`, `y`.
    pub fn fill_text(&self, text: &str, x: f64, y: f64) -> Result<(), Error> {
        #[cfg(target_arch = "wasm32")]
        {
            self.context
                .fill_text(text, x, y)
                .map_err(Error::thrown("CanvasRenderingContext2D.fillText"))
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = (text, x, y);
            Err(Error::Unsupported)
        }
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    #[test]
    fn every_text_call_is_unsupported_on_the_host() {
        let canvas = Canvas::host(4, 4);
        let unsupported = Err(Error::Unsupported);
        assert_eq!(canvas.set_font("bold 12px sans-serif"), unsupported);
        assert_eq!(canvas.set_text_align(TextAlign::Center), unsupported);
        assert_eq!(canvas.set_text_baseline(TextBaseline::Middle), unsupported);
        assert_eq!(canvas.measure_text("text"), Err(Error::Unsupported));
        assert_eq!(canvas.fill_text("text", 0.0, 0.0), unsupported);
    }

    #[test]
    fn text_placement_uses_the_css_keywords() {
        let aligns = [TextAlign::Left, TextAlign::Center, TextAlign::Right];
        assert_eq!(aligns.map(TextAlign::keyword), ["left", "center", "right"]);
        let baselines = [
            TextBaseline::Top,
            TextBaseline::Middle,
            TextBaseline::Alphabetic,
            TextBaseline::Bottom,
        ];
        assert_eq!(
            baselines.map(TextBaseline::keyword),
            ["top", "middle", "alphabetic", "bottom"]
        );
    }
}
