//! The wasm-pack package React imports as `color`: `logic-color`'s conversion,
//! returned as a JavaScript object (ADR-0035 §5).

use logic_color::ColorResult;
use wasm_bindgen::prelude::*;

/// Convert a color string from one format to all 6 formats.
/// Returns a JS object with keys: hex, rgb, hsl, lab, lch, oklch.
/// The source format key preserves the original input string exactly.
#[wasm_bindgen]
pub fn convert_color(source: &str, source_format: &str) -> Result<JsValue, JsError> {
    let result = logic_color::convert_color(source, source_format)
        .map_err(|e| JsError::new(&format!("Failed to convert color: {e}")))?;

    let obj = js_sys::Object::new();
    for (key, value) in entries(result) {
        // Keep `{e:?}`: formatting the `JsValue` keeps `debugString` in
        // `color.js`, so the glue stays as React has had it.
        js_sys::Reflect::set(&obj, &key.into(), &value.into())
            .map_err(|e| JsError::new(&format!("Failed to convert color: {e:?}")))?;
    }

    Ok(obj.into())
}

/// The object's keys and values, in the order they are set.
fn entries(result: ColorResult) -> [(&'static str, String); 6] {
    [
        ("hex", result.hex),
        ("rgb", result.rgb),
        ("hsl", result.hsl),
        ("lab", result.lab),
        ("lch", result.lch),
        ("oklch", result.oklch),
    ]
}

// `convert_color` itself needs a JavaScript host: `js_sys` panics off wasm32.
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entries_pair_each_key_with_its_own_field_in_order() {
        let result = ColorResult {
            hex: "1".to_string(),
            rgb: "2".to_string(),
            hsl: "3".to_string(),
            lab: "4".to_string(),
            lch: "5".to_string(),
            oklch: "6".to_string(),
        };
        let expected = [
            ("hex", "1"),
            ("rgb", "2"),
            ("hsl", "3"),
            ("lab", "4"),
            ("lch", "5"),
            ("oklch", "6"),
        ];
        assert_eq!(entries(result), expected.map(|(k, v)| (k, v.to_string())));
    }
}
