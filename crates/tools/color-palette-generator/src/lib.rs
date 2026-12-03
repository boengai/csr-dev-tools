//! Color Palette Generator, `main`'s
//! `src/components/feature/color/ColorPaletteGenerator.tsx`: a base colour, from
//! a picker or typed as hex, and a harmony, made into five swatches. The same
//! colour and harmony always give the same palette, so it runs live. It saves
//! the colour and the harmony, and never the palette. The hex that is typed
//! waits for a pause before the palette is made (`setOptionsDebounced`); the
//! harmony and the picker are not typed, and make it at once.

mod options;

use logic_color_palette::{format_palette_as_css, palette};
use registry::{StorageKey, ToolKey};
use ui::entry::{Generator, ToolEntry, ToolView};
use ui::shells::generator::{LiveTypedSwatchesProps, Swatch, Swatches, SwatchesOutput};

use self::options::{Palette, draw};

pub static ENTRY: ToolEntry<Generator> = ui::tool_entry!(
    ColorPaletteGenerator,
    extern "color_palette_generator" fn ColorPaletteGeneratorEntry() -> ToolView<Generator>
);

#[expect(non_snake_case, reason = "ADR-0035 §7 names the entry so")]
fn ColorPaletteGeneratorEntry((): ()) -> ToolView<Generator> {
    ToolView::generator_live_typed_swatches(LiveTypedSwatchesProps {
        title: ToolKey::ColorPaletteGenerator.tool().name.to_owned(),
        description: Some(ToolKey::ColorPaletteGenerator.tool().description.to_owned()),
        trigger_label: "Generate",
        storage_key: StorageKey::COLOR_PALETTE_GENERATOR,
        options: draw,
        generate: swatches,
        output: SwatchesOutput {
            label: "Palette",
            copy_all_label: "palette as CSS",
            item_label: "color",
            placeholder: "Pick a base color to generate a palette",
        },
    })
}

/// The swatches for the options: each colour as its hex, which a press copies,
/// and says its hex, RGB and HSL. A bad hex, typed or saved, is an input error
/// for the status slot.
fn swatches(options: &Palette) -> Result<Swatches, String> {
    let colors = palette(&options.hex, options.harmony)?;
    Ok(Swatches {
        copy_all: format_palette_as_css(&colors),
        swatches: colors
            .into_iter()
            .map(|color| Swatch {
                details: vec![color.hex.clone(), color.rgb.clone(), color.hsl_label()],
                value: color.hex.clone(),
                color: color.hex,
            })
            .collect(),
    })
}

#[cfg(test)]
mod tests;
