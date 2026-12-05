//! The layout a [`ToolView`](super::ToolView) was drawn in: one marker for each
//! shell, which [`tool_entry!`](crate::tool_entry) checks against the Tool's
//! layout in the registry.

use registry::Layout;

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

/// The marker of [`ComparatorShell`](crate::shells::comparator)'s view.
pub struct Comparator;

impl sealed::Sealed for Comparator {}

impl LayoutMarker for Comparator {
    const LAYOUT: Layout = Layout::Comparator;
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
