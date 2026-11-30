//! [`ToolEntry`]: a Tool's loader, as [`tool_entry!`](crate::tool_entry)
//! declares it.
//!
//! On wasm32 it is the `LazyLoader` that `wasm_split::lazy_loader!` builds:
//! the entry is split into its own module, and `call` runs it through the
//! `extern "C"` import the macro declares for it.
//!
//! On the host it holds the entry itself. `lazy_loader!`'s host branch,
//! `LazyLoader::preloaded`, transmutes the entry from the Rust ABI to
//! `extern "C"`, so every `call` through it is undefined behaviour (Miri:
//! "calling a function with calling convention "Rust" using calling
//! convention "C""). `LazyLoader`'s sound constructor is `unsafe`, which the
//! workspace forbids, so the host does not build a `LazyLoader` at all.

use super::ToolView;

pub struct ToolEntry<L> {
    #[cfg(target_arch = "wasm32")]
    loader: wasm_splitter::LazyLoader<(), ToolView<L>>,
    #[cfg(not(target_arch = "wasm32"))]
    entry: fn(()) -> ToolView<L>,
}

#[cfg(target_arch = "wasm32")]
impl<L> ToolEntry<L> {
    /// What [`tool_entry!`](crate::tool_entry) wraps `lazy_loader!` in.
    #[doc(hidden)]
    pub const fn __split(loader: wasm_splitter::LazyLoader<(), ToolView<L>>) -> Self {
        Self { loader }
    }

    /// Fetches the entry's module. `false` when it failed to load.
    pub async fn load(&'static self) -> bool {
        self.loader.load().await
    }

    /// Runs the entry, once [`load`](Self::load) has returned `true`.
    pub fn call(&'static self, props: ()) -> wasm_splitter::Result<ToolView<L>> {
        self.loader.call(props)
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl<L> ToolEntry<L> {
    /// What [`tool_entry!`](crate::tool_entry) builds on the host.
    #[doc(hidden)]
    pub const fn __host(entry: fn(()) -> ToolView<L>) -> Self {
        Self { entry }
    }

    /// The host has no modules to fetch, so an entry is always loaded, as
    /// `LazyLoader::preloaded` would say. Awaited as the wasm32 `load` is.
    pub fn load(&'static self) -> impl Future<Output = bool> {
        std::future::ready(true)
    }

    /// Runs the entry directly, through its own Rust ABI.
    pub fn call(&'static self, props: ()) -> wasm_splitter::Result<ToolView<L>> {
        Ok((self.entry)(props))
    }
}
