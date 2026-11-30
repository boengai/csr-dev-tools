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

mod sealed {
    pub trait Sealed {}
}

/// A Tool's lazy loader, as [`tool_entry!`](crate::tool_entry) declares it.
pub type ToolEntry<L> = wasm_splitter::LazyLoader<(), ToolView<L>>;

/// What [`tool_entry!`](crate::tool_entry) expands to. Not for Tools to name.
#[doc(hidden)]
pub mod __private {
    use registry::TOOLS;
    pub use registry::{Layout, ToolKey};
    /// `lazy_loader!` names its crate `wasm_split`.
    pub use wasm_splitter as wasm_split;

    use super::LayoutMarker;

    /// `TOOLS` is generated in `ToolKey` order, so the key is its row.
    pub const fn registry_layout(key: ToolKey) -> Layout {
        TOOLS[key as usize].layout
    }

    /// Whether a view drawn in `L` is the one the registry names for `key`.
    pub const fn layout_matches<L: LayoutMarker>(key: ToolKey) -> bool {
        registry_layout(key) as u8 == L::LAYOUT as u8
    }
}

/// Declares a Tool's entry: its `lazy_loader!`, and a `const` assertion that
/// the entry returns the view its registry layout names. A Tool crate holds
/// exactly one. The key is the `ToolKey` variant, the module is the key in
/// snake case, and the entry is the key in Pascal case plus `Entry`. The entry
/// takes `()`, since a Tool takes no props.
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
///         title: "Aspect Ratio Calculator".to_owned(),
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
/// the assertion (E0080, a `const` that does not evaluate):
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
///         title: "Hash Generator".to_owned(),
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
        use $crate::entry::__private::wasm_split;
        wasm_split::lazy_loader!(extern $module fn $entry(props: ()) -> $crate::entry::ToolView<$layout>)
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
