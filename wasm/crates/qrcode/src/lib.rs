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
