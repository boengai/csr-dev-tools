//! The SVG for a symbol: a background, then one square per dark module.

/// Build an SVG string from QR modules.
pub(crate) fn build_svg(
    modules: &[bool],
    qr_size: usize,
    pixel_size: usize,
    margin: usize,
    fg: &str,
    bg: &str,
) -> String {
    let total_size = (qr_size + 2 * margin) * pixel_size;

    let mut squares = String::new();
    squares.extend(
        modules
            .iter()
            .enumerate()
            .filter(|&(_, &dark)| dark)
            .map(|(index, _)| {
                let x = (index % qr_size + margin) * pixel_size;
                let y = (index / qr_size + margin) * pixel_size;
                format!(
                    "<rect x=\"{x}\" y=\"{y}\" width=\"{pixel_size}\" height=\"{pixel_size}\" fill=\"{fg}\"/>"
                )
            }),
    );

    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {total_size} {total_size}\" width=\"{total_size}\" height=\"{total_size}\">\
         <rect width=\"{total_size}\" height=\"{total_size}\" fill=\"{bg}\"/>\
         {squares}</svg>"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_background_comes_first_then_a_square_per_dark_module() {
        let modules = [true, false, false, true, true, false, false, false, false];
        assert_eq!(
            build_svg(&modules, 3, 4, 1, "#000001", "#fffffe"),
            concat!(
                r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20" width="20" height="20">"#,
                r##"<rect width="20" height="20" fill="#fffffe"/>"##,
                r##"<rect x="4" y="4" width="4" height="4" fill="#000001"/>"##,
                r##"<rect x="4" y="8" width="4" height="4" fill="#000001"/>"##,
                r##"<rect x="8" y="8" width="4" height="4" fill="#000001"/>"##,
                "</svg>",
            )
        );
    }
}
