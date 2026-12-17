//! Mermaid Renderer, `main`'s
//! `src/components/feature/code/MermaidRenderer.tsx`: Mermaid syntax, the
//! diagram drawn from it, and that diagram as an SVG or a PNG file. A refused
//! source offers an Auto-fix where one is known. The Mermaid bridge draws and
//! the `DOMPurify` bridge sanitises what it drew (ADR-0033 §1). It saves the
//! source, moves a draft saved under the older key, and takes the source DB
//! Diagram hands over, as `main` does.

mod draw;
mod files;

use std::future::Future;

use bridges::BridgeError;
use logic_mermaid_renderer::suggest_fix;
use registry::{StorageKey, ToolKey};
use ui::entry::{ToolEntry, ToolView, Transformer};
use ui::shells::transformer::{
    Diagram, DiagramFile, Diagrammed, Preset, Repair, TransformerDiagramShellProps,
};

pub static ENTRY: ToolEntry<Transformer> = ui::tool_entry!(
    MermaidRenderer,
    extern "mermaid_renderer" fn MermaidRendererEntry() -> ToolView<Transformer>
);

#[expect(non_snake_case, reason = "ADR-0035 §7 names the entry so")]
fn MermaidRendererEntry((): ()) -> ToolView<Transformer> {
    ToolView::transformer_code_diagram_saved::<Mermaid>(
        TransformerDiagramShellProps {
            title: ToolKey::MermaidRenderer.tool().name.to_owned(),
            description: Some(ToolKey::MermaidRenderer.tool().description.to_owned()),
            trigger_label: "Render",
            source_label: "Mermaid Syntax".to_owned(),
            source_placeholder: "Enter Mermaid diagram syntax...".to_owned(),
            result_label: "Preview",
            result_placeholder: "Write Mermaid syntax, or pick an example, to see the diagram"
                .to_owned(),
        },
        StorageKey::MERMAID_RENDERER,
    )
}

struct Mermaid;

impl Diagrammed for Mermaid {
    const EXAMPLES: &'static [Preset] = &[
        Preset {
            label: "Flowchart",
            source: "flowchart TD\n    A --> B",
        },
        Preset {
            label: "Sequence",
            source: "sequenceDiagram\n    Alice->>Bob: Hello",
        },
        Preset {
            label: "Class",
            source: "classDiagram\n    Animal <|-- Duck",
        },
        Preset {
            label: "State",
            source: "stateDiagram-v2\n    [*] --> Active",
        },
        Preset {
            label: "Gantt",
            source: "gantt\n    title Project\n    section A\n    Task 1: a1, 2024-01-01, 30d",
        },
        Preset {
            label: "Pie",
            source: "pie\n    title Distribution\n    \"A\": 40\n    \"B\": 30\n    \"C\": 30",
        },
    ];

    const FILES: &'static [DiagramFile] = &[
        DiagramFile {
            label: "SVG",
            filename: "mermaid-diagram.svg",
            mime_type: "image/svg+xml",
            bytes: files::svg,
        },
        DiagramFile {
            label: "PNG",
            filename: "mermaid-diagram.png",
            mime_type: "image/png",
            bytes: files::png,
        },
    ];

    const OLDER_KEY: StorageKey = StorageKey::MERMAID_RENDERER_OLDER;

    fn draw(source: String) -> impl Future<Output = Result<Diagram, BridgeError>> {
        draw::on_the_page(source)
    }

    fn repair(source: &str, error: &str) -> Option<Repair> {
        // Said where Mermaid said nothing, and `main` offers no fix for that.
        if error == draw::UNSAID {
            return None;
        }
        suggest_fix(source, error).map(|fix| Repair {
            label: format!("Auto-fix: {}", fix.rule.description()),
            source: fix.source,
        })
    }
}

#[cfg(test)]
mod tests;
