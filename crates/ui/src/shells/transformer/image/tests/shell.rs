//! The `image` output through the whole shell, around a Tool that makes one.

use dioxus::core::Mutation;
use dioxus::prelude::*;

use super::drawn::Drawn;
use super::*;
use crate::frame::presentation::ToolPresentation;
use crate::shells::transformer::source::{Source, text_source};
use crate::shells::transformer::tool::Tool;
use crate::shells::transformer::{SourceButton, TransformerImageShellProps, TransformerShell};
use crate::test_support::click::{click, click_listeners, with_clicks};
use crate::test_support::templates::Templates;

#[expect(
    clippy::unnecessary_wraps,
    reason = "a SourceButton's source is a function of this type"
)]
fn given() -> Option<String> {
    Some("hello".to_owned())
}

fn app() -> Element {
    let register_reset = use_callback(|_: Option<EventHandler<()>>| {});
    use_context_provider(|| ToolPresentation::Page { register_reset });
    let tool = Tool::from(TransformerImageShellProps {
        title: "T".to_owned(),
        description: None,
        trigger_label: "Go",
        source_label: "S".to_owned(),
        source_placeholder: String::new(),
        result_label: "QR Code".to_owned(),
        result_placeholder: "Type something".to_owned(),
        compute: |source| Ok(TransformerImage::new(source, "qr-code.png", PNG)),
    })
    .with_source_button(SourceButton {
        label: "Give",
        source: given,
    });
    rsx! {
        TransformerShell { tool, source: text_source as Source, storage: None }
    }
}

/// The Tool's source runs through the shell to the preview: before it
/// there is the placeholder, after it the image.
#[test]
fn a_source_runs_to_the_preview() {
    let mut dom = VirtualDom::new(app);
    let first = Drawn(dom.rebuild_to_vec().edits, Templates::default());
    assert!(first.texts().contains(&"Type something".to_owned()));
    assert_eq!(first.attribute("src"), Vec::<String>::new());
    let mut after = Vec::new();
    with_clicks(|| {
        for id in click_listeners(&mut dom) {
            after = click(&mut dom, id);
            // The button the Tool gave is the one that sets the source;
            // the others only clear or run what is there.
            if after
                .iter()
                .any(|edit| matches!(edit, Mutation::SetAttribute { name: "src", .. }))
            {
                break;
            }
        }
    });
    let drawn = Drawn(after, Templates::default());
    assert_eq!(drawn.attribute("src"), [PNG]);
    assert!(drawn.attribute("alt").contains(&"hello".to_owned()));
}
