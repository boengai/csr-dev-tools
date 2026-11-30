use dioxus::prelude::*;
use registry::{Layout, TOOLS, ToolKey};

use super::__private::{layout_matches, names_match, package_matches, registry_layout};
use super::names::is_kebab_key;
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
}

/// Polls `future` to completion on this thread. A host entry's `load` is ready
/// on its first poll.
fn block_on<F: std::future::Future>(future: F) -> F::Output {
    let mut future = std::pin::pin!(future);
    let mut context = std::task::Context::from_waker(std::task::Waker::noop());
    loop {
        if let std::task::Poll::Ready(output) = future.as_mut().poll(&mut context) {
            return output;
        }
    }
}

/// Through `LazyLoader::preloaded`, this call was undefined behaviour, which
/// `cargo miri test -p ui --lib entry::` reports.
#[test]
fn a_loaded_entry_is_called_through_its_loader() {
    assert!(block_on(ENTRY.load()));
    let view = ENTRY.call(()).map(ToolView::into_element);
    assert!(view.is_ok_and(|element| element.is_ok()));
}

/// The name checks read the key from its `ToolKey` variant, so every
/// registry key must be its variant in kebab case.
#[test]
fn every_key_is_its_variant_in_kebab_case() {
    for tool in &TOOLS {
        let variant = format!("{:?}", tool.key);
        assert!(
            is_kebab_key(&variant, tool.key.as_str()),
            "{variant} is not {}",
            tool.key.as_str()
        );
    }
}

#[test]
fn the_module_and_entry_are_spelled_from_the_key() {
    // Same length as the right names, so only the spelling can fail them.
    for (module, entry) in [
        ("hash_generator", "HashGeneratorEntrY"),
        ("hash_generator", "HashGenerat0rEntry"),
        ("hash_gen", "HashGeneratorEntry"),
        ("hash_generatoR", "HashGeneratorEntry"),
    ] {
        assert!(
            !names_match("HashGenerator", module, entry),
            "{module} {entry}"
        );
    }
    assert!(names_match(
        "HashGenerator",
        "hash_generator",
        "HashGeneratorEntry"
    ));
    assert!(names_match(
        "Base64Codec",
        "base64_codec",
        "Base64CodecEntry"
    ));
    assert!(!names_match(
        "HashGenerator",
        "aspect_ratio_calculator",
        "HashGeneratorEntry"
    ));
    assert!(!names_match(
        "HashGenerator",
        "hash_generator",
        "HashGenerator"
    ));
    assert!(!names_match(
        "HashGenerator",
        "hash_generator",
        "AspectRatioCalculatorEntry"
    ));
    assert!(!names_match(
        "HashGenerator",
        "hash-generator",
        "HashGeneratorEntry"
    ));
    assert!(!names_match(
        "HashGenerator",
        "hash_generators",
        "HashGeneratorEntry"
    ));
}

/// Hash Generator's crate cannot declare Aspect Ratio Calculator's entry, and
/// so cannot be checked against its layout.
#[test]
fn the_entry_is_in_its_own_tool_crate() {
    assert!(package_matches("HashGenerator", "tool-hash-generator"));
    assert!(!package_matches(
        "AspectRatioCalculator",
        "tool-hash-generator"
    ));
    assert!(!package_matches("HashGenerator", "hash-generator"));
    assert!(!package_matches("HashGenerator", "tool-hash-generator-2"));
    assert!(!package_matches("HashGenerator", "app"));
    assert!(!package_matches("HashGenerator", "tool_hash-generator"));
    assert!(!package_matches("HashGenerator", "tool-hash-gen"));
    assert!(package_matches("HashGenerator", "ui"));
    assert!(!package_matches("HashGenerator", "ux"));
    assert!(!package_matches("HashGenerator", "ai"));
    assert!(!package_matches("HashGenerator", "uix"));
    assert!(!package_matches("HashGenerator", "u"));
    assert!(!package_matches("HashGenerator", ""));
}

/// The `compile_fail` doctest proves the layout assertion only if nothing but
/// the key separates it from the doctest that compiles.
#[test]
fn the_failing_doctest_is_its_twin_with_another_key() {
    let source = include_str!("../entry.rs");
    let block = |fence: &str| -> String {
        let (_, after) = source.split_once(fence).unwrap_or_default();
        let (block, _) = after.split_once("/// ```\n").unwrap_or_default();
        block.to_owned()
    };
    let passing = passing_doctest();
    let failing = block("/// ```compile_fail,E0080\n");
    assert!(passing.contains("AspectRatioCalculator,"));
    assert_eq!(
        failing
            .replace("HashGenerator", "AspectRatioCalculator")
            .replace("hash_generator", "aspect_ratio_calculator"),
        passing
    );
}

/// A `compile_fail` doctest on `names_match`, by its order there.
fn names_doctest(nth: usize) -> String {
    let source = include_str!("names.rs");
    let fence = "/// ```compile_fail,E0080\n";
    let after = source.split(fence).nth(nth + 1).unwrap_or_default();
    let (block, _) = after.split_once("/// ```\n").unwrap_or_default();
    block.to_owned()
}

/// The passing doctest on `tool_entry!`.
fn passing_doctest() -> String {
    let source = include_str!("../entry.rs");
    let (_, after) = source.split_once("/// ```\n").unwrap_or_default();
    let (block, _) = after.split_once("/// ```\n").unwrap_or_default();
    block.to_owned()
}

/// The doctests on `names_match` prove its assertion only if each is the
/// passing doctest with one name changed.
#[test]
fn the_failing_name_doctests_are_twins_with_one_name_changed() {
    let passing = passing_doctest();
    assert!(passing.contains("\"aspect_ratio_calculator\" fn AspectRatioCalculatorEntry()"));
    for (nth, wrong, right) in [
        (0, "\"aspect_ratio_calc\"", "\"aspect_ratio_calculator\""),
        (1, "AspectRatioCalculatorView", "AspectRatioCalculatorEntry"),
    ] {
        let failing = names_doctest(nth);
        assert!(failing.contains(wrong), "doctest {nth} lacks {wrong}");
        assert_eq!(failing.replace(wrong, right), passing, "doctest {nth}");
    }
    assert_eq!(names_doctest(2), "");
}
