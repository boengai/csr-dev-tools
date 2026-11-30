use dioxus::prelude::*;
use registry::{Layout, ToolKey};

use super::__private::{layout_matches, registry_layout};
use super::{Custom, ToolEntry, ToolView};
use crate::frame::tool_frame::{DialogSize, ToolFrameProps};

/// Built on both targets, so `cargo clippy --target wasm32-unknown-unknown`
/// compiles the real `lazy_loader!` expansion through `ui`.
static ENTRY: ToolEntry<Custom> = crate::tool_entry!(
    AspectRatioCalculator,
    extern "aspect_ratio_calculator" fn AspectRatioCalculatorEntry() -> ToolView<Custom>
);

#[expect(non_snake_case, reason = "ADR-0035 §7 names the entry so")]
fn AspectRatioCalculatorEntry((): ()) -> ToolView<Custom> {
    ToolView::frame(ToolFrameProps {
        title: "Aspect Ratio Calculator".to_owned(),
        description: None,
        size: DialogSize::Screen,
        triggers: vec![],
        on_trigger: None,
        on_reset: None,
        children: rsx! {},
    })
}

#[test]
fn the_registry_layout_is_read_by_key() {
    assert_eq!(
        registry_layout(ToolKey::AspectRatioCalculator),
        Layout::Custom
    );
    assert_eq!(registry_layout(ToolKey::HashGenerator), Layout::Transformer);
}

#[test]
fn only_a_custom_tool_matches_tool_frames_view() {
    assert!(layout_matches::<Custom>(ToolKey::AspectRatioCalculator));
    assert!(!layout_matches::<Custom>(ToolKey::HashGenerator));
}

#[test]
fn the_entry_returns_tool_frames_view() {
    assert!(AspectRatioCalculatorEntry(()).into_element().is_ok());
    let _ = &ENTRY;
}
