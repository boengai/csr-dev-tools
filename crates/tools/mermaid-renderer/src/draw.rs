//! The Tool's question to the two bridges: Mermaid draws, and `DOMPurify`
//! sanitises what it drew before the page, a copy or a file gets it.

use bridges::BridgeError;
use bridges::SanitizedMarkup;
use bridges::dompurify::sanitize_diagram;
use bridges::mermaid::{self, Rendered};
use logic_mermaid_renderer::math_labels_notice;
use ui::shells::transformer::Diagram;

/// Shown for a source Mermaid refused without a message.
pub(crate) const UNSAID: &str = "Invalid Mermaid syntax";

/// What draws: the bridges on the page, and a stand-in in the tests, since the
/// host has no browser to load a bridge in.
pub(crate) trait Engine {
    async fn render(&self, source: &str) -> Result<Rendered, BridgeError>;
    async fn sanitize(&self, svg: &str) -> Result<SanitizedMarkup, BridgeError>;
}

struct Bridges;

impl Engine for Bridges {
    async fn render(&self, source: &str) -> Result<Rendered, BridgeError> {
        mermaid::render(&platform::bridges::MERMAID.to_string(), source).await
    }

    async fn sanitize(&self, svg: &str) -> Result<SanitizedMarkup, BridgeError> {
        sanitize_diagram(&platform::bridges::DOMPURIFY.to_string(), svg).await
    }
}

pub(crate) async fn on_the_page(source: String) -> Result<Diagram, BridgeError> {
    drawn(&Bridges, &source).await
}

pub(crate) async fn drawn(engine: &impl Engine, source: &str) -> Result<Diagram, BridgeError> {
    let rendered = engine.render(source).await.map_err(said)?;
    let svg = engine.sanitize(&rendered.svg).await?;
    Ok(Diagram {
        svg,
        notices: math_labels_notice(rendered.hidden_math_labels)
            .into_iter()
            .collect(),
    })
}

fn said(error: BridgeError) -> BridgeError {
    match error {
        BridgeError::Engine(message) if message.is_empty() => {
            BridgeError::Engine(UNSAID.to_owned())
        }
        other => other,
    }
}
