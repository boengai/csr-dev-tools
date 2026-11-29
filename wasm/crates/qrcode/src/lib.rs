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

// Only the Ok paths: `JsError` cannot be made off wasm32.
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_png_export_returns_the_logic_crate_data_url() {
        let url = generate_qr_png_data_url("Hello", 25, "#000000", "#ffffff", "M").ok();
        assert_eq!(
            url.as_deref(),
            Some(
                "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAABkAAAAZCAIAAABLixI0AAAArElEQVR4nK1UQQ7AMAji/592l2XpENQmeljSFpGiHWIvEHvxckFFPmqQXwIXMTsFEoQ769dfQt5x1cgRF4B8x55LusMJE79kdwqnCBntfMH0ToMpR1TzojQXCclLWUN7nxNczrkkdVaFTJM1BJeEnpswY4GrPjrVDJYqSGDOR3oVMZn7UJfKJWP4tt2STWi5YFpZ+VVzFTua63cA+7xCDWpM/hPamsKvldjkegB3rKiQjbd6GAAAAABJRU5ErkJggg=="
            )
        );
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
