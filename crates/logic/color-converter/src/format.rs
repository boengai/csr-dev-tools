//! The six formats, in the order `main` lists them, and one value for each.

use logic_color::ColorResult;

/// A colour format: one box of the Tool.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    Hex,
    Rgb,
    Oklch,
    Hsl,
    Lab,
    Lch,
}

impl Format {
    /// The formats, in the order the boxes are drawn.
    pub const ALL: [Self; 6] = [
        Self::Hex,
        Self::Rgb,
        Self::Oklch,
        Self::Hsl,
        Self::Lab,
        Self::Lch,
    ];

    /// The key `logic-color` takes, and the box's `name`.
    pub const fn key(self) -> &'static str {
        match self {
            Self::Hex => "hex",
            Self::Rgb => "rgb",
            Self::Oklch => "oklch",
            Self::Hsl => "hsl",
            Self::Lab => "lab",
            Self::Lch => "lch",
        }
    }

    /// The box's label, which the copy button names too.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Hex => "Hex",
            Self::Rgb => "RGB",
            Self::Oklch => "OKLCH",
            Self::Hsl => "HSL",
            Self::Lab => "LAB",
            Self::Lch => "LCH",
        }
    }

    pub const fn placeholder(self) -> &'static str {
        match self {
            Self::Hex => "#000 or #000000",
            Self::Rgb => "rgb(0, 0, 0)",
            Self::Oklch => "oklch(0 0 0)",
            Self::Hsl => "hsl(0 0% 0%)",
            Self::Lab => "lab(0 0 0)",
            Self::Lch => "lch(0 0 0)",
        }
    }

    /// What the status slot says when the box's text is not a colour. Every
    /// way of failing gets it, as on `main`.
    pub const fn error_message(self) -> &'static str {
        match self {
            Self::Hex => "Enter a valid hex color (e.g., #3B82F6)",
            Self::Rgb => "Enter a valid RGB color (e.g., rgb(59, 130, 246))",
            Self::Oklch => "Enter a valid OKLCH color (e.g., oklch(0.65 0.20 260))",
            Self::Hsl => "Enter a valid HSL color (e.g., hsl(217 91% 60%))",
            Self::Lab => "Enter a valid LAB color (e.g., lab(54 -4 49))",
            Self::Lch => "Enter a valid LCH color (e.g., lch(54 49 97))",
        }
    }

    const fn index(self) -> usize {
        self as usize
    }
}

/// The text of each box.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Fields {
    values: [String; 6],
}

impl Fields {
    pub fn get(&self, format: Format) -> &str {
        &self.values[format.index()]
    }

    pub(crate) fn set(&mut self, format: Format, value: String) {
        self.values[format.index()] = value;
    }

    pub(crate) fn from_colors(colors: ColorResult) -> Self {
        Self {
            values: [
                colors.hex,
                colors.rgb,
                colors.oklch,
                colors.hsl,
                colors.lab,
                colors.lch,
            ],
        }
    }

    /// Only `format` holding `value`; every other box empty.
    pub(crate) fn only(format: Format, value: String) -> Self {
        let mut fields = Self::default();
        fields.set(format, value);
        fields
    }
}
