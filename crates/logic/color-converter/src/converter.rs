//! What the Tool holds and what each thing the visitor does changes.

use logic_aspect_ratio::trim_js;
use logic_color::convert_color;

use crate::format::{Fields, Format};

/// The colour the picker shows while the Hex box is not `#rrggbb`, the only
/// form `<input type="color">` takes.
const PICKER_FALLBACK: &str = "#000000";

/// What typing into a box leaves to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Typed {
    /// The box is blank: there is nothing to convert, and the error is gone.
    Blank,
    /// The text is to be converted once the visitor pauses: [`Converter::settle`].
    Pending,
}

/// The six boxes and the error the last conversion ended in.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Converter {
    fields: Fields,
    error: Option<&'static str>,
}

impl Converter {
    /// The Tool as it opens: `main` seeds the RGB box with a colour of its own
    /// choosing and converts it at once.
    pub fn seeded(red: u8, green: u8, blue: u8) -> Self {
        let mut converter = Self::default();
        converter.settle(Format::Rgb, &format!("rgb({red}, {green}, {blue})"));
        converter
    }

    pub const fn fields(&self) -> &Fields {
        &self.fields
    }

    pub const fn error(&self) -> Option<&'static str> {
        self.error
    }

    /// `value` typed into the box of `format`. The other boxes keep what they
    /// hold until it is converted. A blank box clears the error at once, as
    /// `main`'s `isEmpty` does, and the other boxes are left as they are.
    pub fn type_into(&mut self, format: Format, value: String) -> Typed {
        let blank = trim_js(&value).is_empty();
        self.fields.set(format, value);
        if blank {
            self.error = None;
            Typed::Blank
        } else {
            Typed::Pending
        }
    }

    /// Converts `value`, which is in the box of `format`. A colour fills every
    /// box (the source's own keeps its text as typed) and clears the error. Any
    /// other text leaves the box of `format` holding it, every other box empty,
    /// and the error `format` names.
    pub fn settle(&mut self, format: Format, value: &str) {
        if let Ok(colors) = convert_color(value, format.key()) {
            self.fields = Fields::from_colors(colors);
            self.error = None;
        } else {
            self.fields = Fields::only(format, value.to_owned());
            self.error = Some(format.error_message());
        }
    }

    /// What the colour picker shows: the Hex box when it is `#rrggbb`, else
    /// black.
    pub fn picker_value(&self) -> &str {
        let hex = self.fields.get(Format::Hex);
        match hex.as_bytes() {
            [b'#', digits @ ..]
                if digits.len() == 6 && digits.iter().all(u8::is_ascii_hexdigit) =>
            {
                hex
            }
            _ => PICKER_FALLBACK,
        }
    }
}
