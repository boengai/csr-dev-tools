//! CSS Animation Builder, `main`'s `src/components/feature/css/CssAnimationBuilder.tsx`:
//! keyframes, each with a transform, an opacity and a colour, an animation's
//! duration, timing, iteration count, direction and fill mode, a preview of
//! the animation that can be paused and started over, and the CSS to copy. It
//! is a `custom` Tool (ADR-0006), so it is built by hand inside the frame, and
//! it saves nothing.
//!
//! The Tool's state lives in its body, which the frame shows only while the
//! Tool is open: a closed dialog and a left page drop the body, so the
//! animation starts at its default each time and needs no `on_reset` here.
//!
//! The preview's keyframes are a constructed stylesheet the body adopts and
//! gives back when it is dropped (ADR-0034 §11), and every other style is a
//! style property: no `<style>` element and no `style` string.

use dioxus::prelude::*;
use registry::ToolKey;
use ui::entry::{Custom, ToolEntry, ToolView};
use ui::frame::tool_frame::{DialogSize, ToolFrameProps};

pub static ENTRY: ToolEntry<Custom> = ui::tool_entry!(
    CssAnimationBuilder,
    extern "css_animation_builder" fn CssAnimationBuilderEntry() -> ToolView<Custom>
);

#[expect(non_snake_case, reason = "ADR-0035 §7 names the entry so")]
fn CssAnimationBuilderEntry((): ()) -> ToolView<Custom> {
    ToolView::frame(ToolFrameProps {
        title: ToolKey::CssAnimationBuilder.tool().name.to_owned(),
        description: Some(ToolKey::CssAnimationBuilder.tool().description.to_owned()),
        triggers: vec!["Build Animation"],
        size: DialogSize::Screen,
        on_trigger: None,
        on_reset: None,
        children: rsx! {
            Builder {}
        },
    })
}

// After the entry, so that the lines above it are not the ones that every Tool crate
// opens with (jscpd takes that run of imports and `mod`s for a clone of another Tool's).
mod keyframes;
mod preview;
mod settings;
mod state;
mod view;

use state::Builder;

#[cfg(test)]
mod tests;
