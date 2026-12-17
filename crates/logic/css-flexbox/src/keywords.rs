//! The four keyword sets `main`'s selects offer, as enums: each is the CSS
//! keywords of one property, in the order the select lists them.

/// An enum of CSS keywords, with the keyword of each, all of them in order,
/// and the one a select option names. The variant marked `#[default]` is the
/// one `main`'s `DEFAULT_CONTAINER` holds.
macro_rules! keywords {
    ($(#[$meta:meta])* $name:ident { $($(#[$attr:meta])* $variant:ident => $value:literal,)* }) => {
        $(#[$meta])*
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
        pub enum $name {
            $($(#[$attr])* $variant,)*
        }

        impl $name {
            /// The values, in the order `main`'s select lists them.
            pub const ALL: &'static [Self] = &[$(Self::$variant,)*];

            /// The CSS keyword, which is also what the select's option is called.
            pub const fn value(self) -> &'static str {
                match self {
                    $(Self::$variant => $value,)*
                }
            }

            /// The value a select option names, or `None` for any other text.
            pub fn from_value(value: &str) -> Option<Self> {
                Self::ALL.iter().copied().find(|keyword| keyword.value() == value)
            }
        }
    };
}

keywords! {
    /// `flex-direction`.
    Direction {
        #[default]
        Row => "row",
        Column => "column",
        RowReverse => "row-reverse",
        ColumnReverse => "column-reverse",
    }
}

keywords! {
    /// `justify-content`.
    Justify {
        #[default]
        Start => "flex-start",
        Center => "center",
        End => "flex-end",
        SpaceBetween => "space-between",
        SpaceAround => "space-around",
        SpaceEvenly => "space-evenly",
    }
}

keywords! {
    /// `align-items`.
    Align {
        Start => "flex-start",
        Center => "center",
        End => "flex-end",
        #[default]
        Stretch => "stretch",
        Baseline => "baseline",
    }
}

keywords! {
    /// `flex-wrap`.
    Wrap {
        #[default]
        No => "nowrap",
        Wrap => "wrap",
        Reverse => "wrap-reverse",
    }
}
