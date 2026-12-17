//! What Mermaid Renderer decides by itself, around the engine: the Auto-fix it
//! offers for a source Mermaid refused, the line that says a math label was
//! left out, and the size of the PNG file. Each is `main`'s own behaviour.

mod arrows;
mod boxes;
mod fix;
mod png;
mod text;

pub use fix::{Fix, Rule, suggest_fix};
pub use png::{PngSize, png_size};

/// The line under a diagram that was drawn without `count` math labels, which
/// are HTML and so cannot be part of the SVG.
pub fn math_labels_notice(count: u32) -> Option<String> {
    match count {
        0 => None,
        1 => {
            Some("A math label ($$…$$) can't be drawn, so it's left out of the diagram.".to_owned())
        }
        _ => Some(format!(
            "{count} math labels ($$…$$) can't be drawn, so they're left out of the diagram."
        )),
    }
}
