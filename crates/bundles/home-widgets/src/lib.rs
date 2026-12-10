//! The home page's six default widgets' Tools in one module (#994, ADR-0035
//! "Amendment, 2026-12-10: a bundle layer"). wasm-split 0.7.10 makes no shared
//! chunks, so each Tool's module copies the code it shares; one module for the
//! six downloads that code once, instead of six round trips behind the main
//! module.
//!
//! The split point is here, and not in `app`, because a loader declared in
//! `app` comes out empty. It is not in `ui` or a Tool crate either: it calls
//! six Tools' entries, and neither may depend on a Tool (ADR-0035 §2).

use dioxus::core::CapturedError;
use dioxus::prelude::*;
use registry::ToolKey;
#[cfg(target_arch = "wasm32")]
use wasm_splitter as wasm_split;
use wasm_splitter::SplitLoaderError;

/// The Tools the module holds: `DEFAULTS` of `ui::app`, which the stamper's
/// `HOME_WIDGETS` lists too (`home_widgets_are_the_defaults` in `app` and the
/// stamper's spec hold the three together).
pub const WIDGETS: [ToolKey; 6] = [
    ToolKey::JsonFormatter,
    ToolKey::UuidGenerator,
    ToolKey::Base64Codec,
    ToolKey::JwtDecoder,
    ToolKey::UnixTimestamp,
    ToolKey::RegexTester,
];

/// How many of the module's Tools a saved layout must hold for its widgets to
/// share the module: fewer, and each Tool loads its own, as on its page, since
/// the module is larger than any one Tool's own.
pub const SHARE_AT_LEAST: usize = 3;

/// Whether the module holds this Tool.
pub fn holds(key: ToolKey) -> bool {
    WIDGETS.contains(&key)
}

/// Whether a layout whose open Tools are `open` has its default widgets share
/// the module.
pub fn shared_by(open: &[ToolKey]) -> bool {
    open.iter().filter(|tool| holds(**tool)).count() >= SHARE_AT_LEAST
}

/// Whether the widget showing `key` takes its Tool from the module: the module
/// holds the Tool, and the layout shares it.
pub fn serves(key: ToolKey, open: &[ToolKey]) -> bool {
    holds(key) && shared_by(open)
}

/// The Tool's view, from the entry the Tool's own module also loads: the
/// code it reaches is in both modules.
#[expect(non_snake_case, reason = "the module is named for its entry")]
fn HomeWidgetsEntry(key: ToolKey) -> Element {
    match key {
        ToolKey::JsonFormatter => tool_json_formatter::JsonFormatterEntry(()).into_element(),
        ToolKey::UuidGenerator => tool_uuid_generator::UuidGeneratorEntry(()).into_element(),
        ToolKey::Base64Codec => tool_base64_codec::Base64CodecEntry(()).into_element(),
        ToolKey::JwtDecoder => tool_jwt_decoder::JwtDecoderEntry(()).into_element(),
        ToolKey::UnixTimestamp => tool_unix_timestamp::UnixTimestampEntry(()).into_element(),
        ToolKey::RegexTester => tool_regex_tester::RegexTesterEntry(()).into_element(),
        _ => rsx! {},
    }
}

#[cfg(target_arch = "wasm32")]
static LOADER: wasm_splitter::LazyLoader<ToolKey, Element> = wasm_splitter::lazy_loader!(
    extern "home_widgets" fn HomeWidgetsEntry(key: ToolKey) -> Element
);

// What the host's loader does in a test: the module is not there until `load`
// has run, as on wasm32, and `FAILS` makes the download fail.
#[cfg(test)]
thread_local! {
    static FAILS: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static LOADED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Fetches the module. `false` when it failed to load.
async fn load() -> bool {
    #[cfg(target_arch = "wasm32")]
    return LOADER.load().await;
    #[cfg(all(not(target_arch = "wasm32"), test))]
    return {
        LOADED.set(!FAILS.get());
        LOADED.get()
    };
    #[cfg(all(not(target_arch = "wasm32"), not(test)))]
    return true;
}

/// The view, once the module has loaded.
#[cfg_attr(
    all(not(target_arch = "wasm32"), not(test)),
    expect(
        clippy::unnecessary_wraps,
        reason = "on wasm32 the loader fails when the module has not loaded"
    )
)]
fn view(key: ToolKey) -> Result<Element, SplitLoaderError> {
    #[cfg(target_arch = "wasm32")]
    return LOADER.call(key);
    #[cfg(all(not(target_arch = "wasm32"), test))]
    return if LOADED.get() {
        Ok(HomeWidgetsEntry(key))
    } else {
        Err(SplitLoaderError::FailedToLoad)
    };
    #[cfg(all(not(target_arch = "wasm32"), not(test)))]
    return Ok(HomeWidgetsEntry(key));
}

/// A default widget's Tool, once the shared module has downloaded. Until then
/// it suspends, so the widget's own `SuspenseBoundary` shows its placeholder.
/// A module that fails to download is an error for the nearest `ErrorBoundary`,
/// as for `LazyTool`.
#[component]
pub fn HomeWidget(tool: ToolKey) -> Element {
    let loaded = use_resource(load);
    if let Ok(view) = view(tool) {
        return view;
    }
    if !loaded.suspend()?() {
        return Err(CapturedError::from_display(SplitLoaderError::FailedToLoad).into());
    }
    view(tool).map_err(CapturedError::from_display)?
}

#[cfg(test)]
mod tests;
