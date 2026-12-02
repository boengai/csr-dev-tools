//! A Tool's entry (ADR-0035 §7 and §9, ADR-0036 §7): the view it returns, the
//! layout marker that view carries, and [`tool_entry!`](crate::tool_entry),
//! which declares the Tool's lazy loader and checks, at compile time, that the
//! marker is the Tool's layout in the registry.
//!
//! The guard: *A Tool entry returns the view of the shell its registry layout
//! names. Only a `custom` Tool returns `ToolFrame`'s view, and its registry
//! entry names the ADR that says why.*

use std::marker::PhantomData;

use dioxus::prelude::*;
use registry::Layout;

use crate::frame::tool_frame::{ToolFrame, ToolFrameProps};

/// What a Tool entry returns. Only a shell or [`ToolView::frame`] builds one,
/// so the marker `L` says which of them drew the Tool.
pub struct ToolView<L> {
    element: Element,
    layout: PhantomData<L>,
}

impl<L: LayoutMarker> ToolView<L> {
    pub(crate) fn new(element: Element) -> Self {
        Self {
            element,
            layout: PhantomData,
        }
    }

    pub fn into_element(self) -> Element {
        self.element
    }
}

impl ToolView<Custom> {
    /// A `custom` Tool's view: the Tool built by hand inside [`ToolFrame`].
    pub fn frame(props: ToolFrameProps) -> Self {
        let ToolFrameProps {
            title,
            description,
            size,
            triggers,
            on_trigger,
            on_reset,
            children,
        } = props;
        Self::new(rsx! {
            ToolFrame {
                title,
                description,
                size,
                triggers,
                on_trigger,
                on_reset,
                {children}
            }
        })
    }
}

/// The layout a [`ToolView`] was drawn in. Each shell has its own marker, added
/// with the shell.
pub trait LayoutMarker: sealed::Sealed {
    const LAYOUT: Layout;
}

/// The marker of [`ToolFrame`]'s view, for a `custom` Tool.
pub struct Custom;

impl sealed::Sealed for Custom {}

impl LayoutMarker for Custom {
    const LAYOUT: Layout = Layout::Custom;
}

/// The marker of [`CodecShell`](crate::shells::codec)'s view.
pub struct Codec;

impl sealed::Sealed for Codec {}

impl LayoutMarker for Codec {
    const LAYOUT: Layout = Layout::Codec;
}

/// The marker of [`FileProcessorShell`](crate::shells::file_processor)'s view.
pub struct FileProcessor;

impl sealed::Sealed for FileProcessor {}

impl LayoutMarker for FileProcessor {
    const LAYOUT: Layout = Layout::FileProcessor;
}

/// The marker of [`GeneratorShell`](crate::shells::generator)'s view.
pub struct Generator;

impl sealed::Sealed for Generator {}

impl LayoutMarker for Generator {
    const LAYOUT: Layout = Layout::Generator;
}

/// The marker of [`TransformerShell`](crate::shells::transformer)'s view.
pub struct Transformer;

impl sealed::Sealed for Transformer {}

impl LayoutMarker for Transformer {
    const LAYOUT: Layout = Layout::Transformer;
}

mod sealed {
    pub trait Sealed {}
}

mod lazy;
mod loader;
mod names;

pub use lazy::{LazyTool, LoadedLater};
pub use loader::ToolEntry;

/// What [`tool_entry!`](crate::tool_entry) expands to. Not for Tools to name.
#[doc(hidden)]
pub mod __private {
    use registry::TOOLS;
    pub use registry::{Layout, ToolKey};
    /// `lazy_loader!` names its crate `wasm_split`.
    pub use wasm_splitter as wasm_split;

    use super::LayoutMarker;
    pub use super::names::{names_match, package_matches};

    /// `TOOLS` is generated in `ToolKey` order, so the key is its row.
    pub const fn registry_layout(key: ToolKey) -> Layout {
        TOOLS[key as usize].layout
    }

    /// Whether a view drawn in `L` is the one the registry names for `key`.
    pub const fn layout_matches<L: LayoutMarker>(key: ToolKey) -> bool {
        registry_layout(key) as u8 == L::LAYOUT as u8
    }
}

/// Declares a Tool's entry: its [`ToolEntry`] (a `lazy_loader!` on wasm32, the
/// entry itself on the host), and a `const` assertion that the entry returns
/// the view its registry layout names. A Tool crate holds
/// exactly one. The key is the `ToolKey` variant, the module is the key in
/// snake case, and the entry is the key in Pascal case plus `Entry`. The entry
/// takes `()`, since a Tool takes no props. The key, module and entry must
/// agree, and the crate must be the key's Tool crate, `tool-<key>` (`ui`'s own
/// tests and doctests excepted).
///
/// `aspect-ratio-calculator` is a `custom` Tool, so its entry returns
/// `ToolFrame`'s view:
///
/// ```
/// use dioxus::prelude::*;
/// use ui::entry::{Custom, ToolEntry, ToolView};
/// use ui::frame::tool_frame::{DialogSize, ToolFrameProps};
///
/// static ENTRY: ToolEntry<Custom> = ui::tool_entry!(
///     AspectRatioCalculator,
///     extern "aspect_ratio_calculator" fn AspectRatioCalculatorEntry() -> ToolView<Custom>
/// );
///
/// #[expect(non_snake_case, reason = "ADR-0035 §7 names the entry so")]
/// fn AspectRatioCalculatorEntry((): ()) -> ToolView<Custom> {
///     ToolView::frame(ToolFrameProps {
///         title: "A Tool".to_owned(),
///         description: None,
///         size: DialogSize::Screen,
///         triggers: vec![],
///         on_trigger: None,
///         on_reset: None,
///         children: rsx! {},
///     })
/// }
/// # let _ = &ENTRY;
/// ```
///
/// `hash-generator` is a `transformer` Tool, so the same entry for it fails
/// the layout assertion:
///
/// ```compile_fail,E0080
/// use dioxus::prelude::*;
/// use ui::entry::{Custom, ToolEntry, ToolView};
/// use ui::frame::tool_frame::{DialogSize, ToolFrameProps};
///
/// static ENTRY: ToolEntry<Custom> = ui::tool_entry!(
///     HashGenerator,
///     extern "hash_generator" fn HashGeneratorEntry() -> ToolView<Custom>
/// );
///
/// #[expect(non_snake_case, reason = "ADR-0035 §7 names the entry so")]
/// fn HashGeneratorEntry((): ()) -> ToolView<Custom> {
///     ToolView::frame(ToolFrameProps {
///         title: "A Tool".to_owned(),
///         description: None,
///         size: DialogSize::Screen,
///         triggers: vec![],
///         on_trigger: None,
///         on_reset: None,
///         children: rsx! {},
///     })
/// }
/// # let _ = &ENTRY;
/// ```
///
/// The two differ only in the key, spelled in its three places, so the second
/// fails on its key's layout alone; a unit test holds them to that. Stable
/// rustdoc ignores the `E0080` (it checks error codes only on nightly), so it
/// documents the expected error rather than pinning it. Unmarked, the second
/// fails with: ``error[E0080]: evaluation panicked: `HashGenerator` is a
/// `transformer` Tool in tool-routes.ts, so its entry must return
/// `TransformerShell`'s view``.
///
/// `names_match`'s doctests do the same for a wrong module and a wrong entry.
#[macro_export]
macro_rules! tool_entry {
    ($key:ident, extern $module:literal fn $entry:ident() -> ToolView<$layout:ty>) => {{
        const _: () = {
            use $crate::entry::__private::{Layout, ToolKey, layout_matches, registry_layout};
            let ok = layout_matches::<$layout>(ToolKey::$key);
            match registry_layout(ToolKey::$key) {
                Layout::Codec => assert!(ok, $crate::__layout_error!($key, "codec", "CodecShell")),
                Layout::Comparator => {
                    assert!(ok, $crate::__layout_error!($key, "comparator", "ComparatorShell"))
                }
                Layout::Custom => assert!(ok, $crate::__layout_error!($key, "custom", "ToolFrame")),
                Layout::FileProcessor => assert!(
                    ok,
                    $crate::__layout_error!($key, "file-processor", "FileProcessorShell")
                ),
                Layout::Generator => {
                    assert!(ok, $crate::__layout_error!($key, "generator", "GeneratorShell"))
                }
                Layout::Transformer => {
                    assert!(ok, $crate::__layout_error!($key, "transformer", "TransformerShell"))
                }
            }
        };
        const _: () = {
            use $crate::entry::__private::{names_match, package_matches};
            assert!(
                names_match(stringify!($key), $module, stringify!($entry)),
                concat!(
                    "`",
                    stringify!($key),
                    "`'s entry must be `extern \"<the key in snake case>\" fn ",
                    stringify!($key),
                    "Entry()` (ADR-0035 §7)"
                )
            );
            assert!(
                package_matches(stringify!($key), env!("CARGO_PKG_NAME")),
                concat!(
                    "`",
                    stringify!($key),
                    "`'s entry must be in its own Tool crate, `tool-<the key>` (ADR-0035 §4)"
                )
            );
        };
        #[cfg(target_arch = "wasm32")]
        {
            use $crate::entry::__private::wasm_split;
            $crate::entry::ToolEntry::__split(wasm_split::lazy_loader!(
                extern $module fn $entry(props: ()) -> $crate::entry::ToolView<$layout>
            ))
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            $crate::entry::ToolEntry::<$layout>::__host($entry)
        }
    }};
}

/// The text the layout assertion fails with.
#[doc(hidden)]
#[macro_export]
macro_rules! __layout_error {
    ($key:ident, $layout:literal, $shell:literal) => {
        concat!(
            "`",
            stringify!($key),
            "` is a `",
            $layout,
            "` Tool in tool-routes.ts, so its entry must return `",
            $shell,
            "`'s view"
        )
    };
}

#[cfg(test)]
mod tests;
