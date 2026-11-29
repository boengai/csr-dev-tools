use wasm_bindgen::prelude::*;

/// Generate a QR code as a PNG data URL.
#[wasm_bindgen]
pub fn generate_qr_png_data_url(
    data: &str,
    size: u32,
    fg: &str,
    bg: &str,
    ec: &str,
) -> Result<String, JsError> {
    logic_qrcode::qr_png_data_url(data, size, fg, bg, ec).map_err(|e| JsError::new(&e))
}

/// Generate a QR code as an SVG string.
#[wasm_bindgen]
pub fn generate_qr_svg_string(
    data: &str,
    size: u32,
    fg: &str,
    bg: &str,
    ec: &str,
) -> Result<String, JsError> {
    logic_qrcode::qr_svg_string(data, size, fg, bg, ec).map_err(|e| JsError::new(&e))
}

// Only the Ok paths: `JsError` cannot be made off wasm32. Each export is
// compared with the logic crate's output from the same build, since other crates
// in one cargo build can change the PNG's compressed bytes.
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_png_export_passes_every_argument_through() {
        let url = generate_qr_png_data_url("Hello", 100, "#112233", "#ddeeff", "H").ok();
        assert_eq!(
            url,
            logic_qrcode::qr_png_data_url("Hello", 100, "#112233", "#ddeeff", "H").ok()
        );
        assert!(url.is_some());
    }

    #[test]
    fn the_svg_export_passes_every_argument_through() {
        let svg = generate_qr_svg_string("Hello", 100, "#112233", "#ddeeff", "H").ok();
        assert_eq!(
            svg,
            logic_qrcode::qr_svg_string("Hello", 100, "#112233", "#ddeeff", "H").ok()
        );
        assert!(svg.is_some());
    }
}
