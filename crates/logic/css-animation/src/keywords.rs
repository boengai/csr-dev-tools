//! The three keyword sets `main`'s selects offer: each is the CSS keywords of
//! one `animation-*` property, in the order the select lists them.

/// Defines the keyword enums: each lists its CSS keywords, and the variant
/// marked `#[default]` is the one `DEFAULT_ANIMATION_CONFIG` holds.
macro_rules! keyword_sets {
    ($($(#[$meta:meta])* $name:ident [$($(#[$attr:meta])* $variant:ident = $value:literal),+ $(,)?])+) => {
        $(
            $(#[$meta])*
            #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
            pub enum $name {
                $($(#[$attr])* $variant),+
            }

            impl $name {
                /// The values, in the order `main`'s select lists them.
                pub const ALL: &'static [Self] = &[$(Self::$variant),+];

                /// The CSS keyword, which is also what the select's option is called.
                pub const fn value(self) -> &'static str {
                    match self {
                        $(Self::$variant => $value),+
                    }
                }

                /// The value a select option names, or `None` for any other text.
                pub fn from_value(text: &str) -> Option<Self> {
                    Self::ALL.iter().copied().find(|keyword| keyword.value() == text)
                }
            }
        )+
    };
}

keyword_sets! {
    /// `animation-timing-function`, the five keywords `main` offers.
    Timing [
        #[default]
        Ease = "ease",
        Linear = "linear",
        EaseIn = "ease-in",
        EaseOut = "ease-out",
        EaseInOut = "ease-in-out",
    ]
    /// `animation-direction`.
    Direction [
        #[default]
        Normal = "normal",
        Reverse = "reverse",
        Alternate = "alternate",
        AlternateReverse = "alternate-reverse",
    ]
    /// `animation-fill-mode`. `main`'s default is `forwards`, not CSS's `none`.
    Fill [
        Unfilled = "none",
        #[default]
        Forwards = "forwards",
        Backwards = "backwards",
        Both = "both",
    ]
}
