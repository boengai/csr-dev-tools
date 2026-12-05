//! SVG Viewer, `main`'s `src/components/feature/image/SvgViewer.tsx`: SVG code
//! with a live preview on a white pane, an Optimize button that rewrites the
//! source (`main`'s `optimizeSvg`, [`logic_svg`]), and a Download of the SVG.
//! It saves nothing, as `main` does not.
//!
//! The source is never read as markup here. The shell sanitises it through the
//! `DOMPurify` bridge, first as SVG only and then as markup, and draws the
//! result in a shadow root, so that a `<style>` in it styles the preview and
//! not the page. This Tool's `compute` hands the source over as it is.

use logic_svg::optimize;
use registry::ToolKey;
use ui::entry::{ToolEntry, ToolView, Transformer};
use ui::shells::transformer::{Rewrite, Rewritten, TransformerSvgShellProps};

pub static ENTRY: ToolEntry<Transformer> = ui::tool_entry!(
    SvgViewer,
    extern "svg_viewer" fn SvgViewerEntry() -> ToolView<Transformer>
);

#[expect(non_snake_case, reason = "ADR-0035 §7 names the entry so")]
fn SvgViewerEntry((): ()) -> ToolView<Transformer> {
    ToolView::transformer_code_rewrite(
        TransformerSvgShellProps {
            title: "SVG Viewer & Optimizer".to_owned(),
            description: Some(ToolKey::SvgViewer.tool().description.to_owned()),
            trigger_label: "Open SVG Viewer",
            source_label: "SVG Code".to_owned(),
            source_placeholder: r#"<svg xmlns="http://www.w3.org/2000/svg" ...>"#.to_owned(),
            result_label: "Preview".to_owned(),
            result_placeholder: "Paste SVG markup on the left to preview it here".to_owned(),
            compute: |source| Ok(source.to_owned()),
        },
        Rewrite {
            label: "Optimize",
            apply: optimized,
            describe: size,
        },
    )
}

/// The source with its metadata, comments and extra white space gone, and the
/// note `main` shows beside it while the source is still that.
fn optimized(source: &str) -> Rewritten {
    let result = optimize(source);
    Rewritten {
        note: result.to_string(),
        source: result.optimized,
    }
}

/// What `main` says of a source no press made: its size in bytes.
fn size(source: &str) -> String {
    format!("Size: {} B", source.len())
}

#[cfg(test)]
mod tests;
