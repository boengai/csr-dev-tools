use dioxus::prelude::*;
use registry::ToolKey;

use super::{FAILS, HomeWidget, LOADED, WIDGETS, holds, serves, shared_by};

/// Every text a render, and what it sets off, draws or changes.
fn drawn(mut dom: VirtualDom) -> Vec<String> {
    let mut texts = Vec::new();
    let mut take = |edits: Vec<dioxus::core::Mutation>| {
        for edit in edits {
            if let dioxus::core::Mutation::CreateTextNode { value, .. }
            | dioxus::core::Mutation::SetText { value, .. } = edit
            {
                texts.push(value);
            }
        }
    };
    take(dom.rebuild_to_vec().edits);
    for _ in 0..4 {
        {
            let mut context = std::task::Context::from_waker(std::task::Waker::noop());
            let work = std::pin::pin!(dom.wait_for_work());
            // Pending when it has nothing left to do, which is as good as ready.
            match std::future::Future::poll(work, &mut context) {
                std::task::Poll::Ready(()) | std::task::Poll::Pending => {}
            }
        }
        take(dom.render_immediate_to_vec().edits);
    }
    texts
}

#[test]
fn the_module_holds_six_distinct_tools() {
    assert_eq!(WIDGETS.len(), 6);
    for (index, tool) in WIDGETS.iter().enumerate() {
        assert!(holds(*tool), "{}", tool.as_str());
        assert!(!WIDGETS[..index].contains(tool), "{} twice", tool.as_str());
    }
    assert!(!holds(ToolKey::HashGenerator));
}

#[test]
fn a_layout_shares_the_module_from_three_of_its_tools_up() {
    assert!(shared_by(&WIDGETS));
    // Three of the six, and the rest are other Tools: still shared.
    assert!(shared_by(&[
        ToolKey::JsonFormatter,
        ToolKey::HashGenerator,
        ToolKey::UuidGenerator,
        ToolKey::UrlParser,
        ToolKey::JwtDecoder,
    ]));
    // Two of the six do not.
    assert!(!shared_by(&[
        ToolKey::JsonFormatter,
        ToolKey::UuidGenerator,
        ToolKey::HashGenerator,
        ToolKey::UrlParser,
        ToolKey::HmacGenerator,
    ]));
    assert!(!shared_by(&[]));
    // A Tool shown in three widgets counts for each of them.
    assert!(shared_by(&[
        ToolKey::JsonFormatter,
        ToolKey::JsonFormatter,
        ToolKey::JsonFormatter
    ]));
}

#[test]
fn a_widget_takes_its_tool_from_the_module_only_when_it_holds_it_and_the_layout_shares_it() {
    let shared = [
        ToolKey::JsonFormatter,
        ToolKey::UuidGenerator,
        ToolKey::Base64Codec,
    ];
    assert!(serves(ToolKey::JsonFormatter, &shared));
    // A Tool the module does not hold, in a layout that shares it.
    assert!(!serves(ToolKey::HashGenerator, &shared));
    // A Tool it holds, in a layout that does not.
    assert!(!serves(
        ToolKey::JsonFormatter,
        &[ToolKey::JsonFormatter, ToolKey::HashGenerator]
    ));
}

fn widget(tool: ToolKey) -> Element {
    rsx! {
        ErrorBoundary {
            handle_error: |errors: ErrorContext| {
                let message = errors.error().map_or_default(|error| error.to_string());
                rsx! { "caught: {message}" }
            },
            HomeWidget { tool }
        }
    }
}

#[component]
fn Shown(tool: ToolKey) -> Element {
    widget(tool)
}

/// The widget starts with the module not there, suspends while it downloads, and
/// shows the Tool once it has. Each of the six draws its own Tool, not a blank.
#[test]
fn a_widget_suspends_until_the_module_has_loaded_and_then_shows_its_tool() {
    for tool in WIDGETS {
        FAILS.set(false);
        LOADED.set(false);
        let texts = drawn(VirtualDom::new_with_props(Shown, ShownProps { tool }));
        assert!(
            !texts.iter().any(|text| text.starts_with("caught: ")),
            "{}: {texts:?}",
            tool.as_str()
        );
        let named = registry::TOOLS
            .iter()
            .find(|entry| entry.key == tool)
            .map(|entry| entry.description);
        assert!(
            named.is_some_and(|description| texts.iter().any(|text| text == description)),
            "{}: {texts:?}",
            tool.as_str()
        );
    }
}

/// What the user sees when the module does not download: the widget fails, and
/// the nearest error boundary (the home page's `Crash`) takes the page, as it
/// does for a Tool whose own module fails.
#[test]
fn a_module_that_does_not_download_is_an_error_for_the_nearest_boundary() {
    FAILS.set(true);
    LOADED.set(false);
    let texts = drawn(VirtualDom::new(|| widget(ToolKey::Base64Codec)));
    FAILS.set(false);
    assert!(
        texts
            .iter()
            .any(|text| text == "caught: Failed to load wasm-split module"),
        "{texts:?}"
    );
}
