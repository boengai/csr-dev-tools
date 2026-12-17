//! React's Pillow reference cases (`PILLOW_LANCZOS_CASES` in
//! `src/test/fixtures/resample-pillow.ts`, outputs of Pillow 13.0.0's
//! `Image.resize(target, LANCZOS, box, reducing_gap)`), exact to the byte.
//! `data/pillow.mjs` writes `data/pillow.json` from that file.

#[cfg(test)]
mod spec {
    use logic_resample::{Rect, ResampleOptions, RgbaPixels, resample_rgba};
    use serde::Deserialize;

    #[derive(Deserialize)]
    struct Dimensions {
        width: u32,
        height: u32,
    }

    #[derive(Deserialize)]
    struct BoxEdges {
        x: f64,
        y: f64,
        width: f64,
        height: f64,
    }

    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Case {
        name: String,
        alpha: bool,
        #[serde(rename = "box")]
        region: BoxEdges,
        expected: Vec<u8>,
        #[serde(default)]
        reducing_gap: Option<f64>,
        source: Dimensions,
        target: Dimensions,
    }

    /// `n` as the byte a `Uint8ClampedArray` of `% 256` values holds.
    fn byte(n: u32) -> u8 {
        u8::try_from(n % 256).unwrap()
    }

    /// `resampleTestPattern`: the same bytes the Pillow generator makes.
    fn pattern(width: u32, height: u32, alpha: bool) -> RgbaPixels {
        let mut data = Vec::new();
        for y in 0..height {
            for x in 0..width {
                for c in 0..3 {
                    data.push(byte(x * 37 + y * 91 + c * 53 + ((x * y) % 7) * 29));
                }
                data.push(if !alpha {
                    255
                } else if (x * 13 + y * 7) % 5 == 0 {
                    0
                } else {
                    byte(x * 29 + y * 17)
                });
            }
        }
        RgbaPixels::new(width, height, data).unwrap()
    }

    fn cases() -> Vec<Case> {
        serde_json::from_str(include_str!("data/pillow.json")).unwrap()
    }

    #[test]
    fn every_case_has_a_name_in_the_react_fixture() {
        let names: Vec<_> = cases().into_iter().map(|case| case.name).collect();
        assert_eq!(
            names,
            [
                "fullBox",
                "fractionalBox",
                "verticalPassFirst",
                "passOrderBoundary",
                "rowOffset",
                "alpha",
                "alphaFractionalBox",
                "reducingGap5x5",
                "reducingGap3x1Box",
                "reducingGap2x2Alpha",
                "reducingGapPartialBlocks",
                "reducingGapFavicon",
                "thumbnailReducingGapFavicon",
                "reducingGapVerticalPassFirst",
            ]
        );
    }

    #[test]
    fn matches_pillow_lanczos_exactly() {
        for case in cases() {
            let source = pattern(case.source.width, case.source.height, case.alpha);
            let region = Rect {
                x: case.region.x,
                y: case.region.y,
                width: case.region.width,
                height: case.region.height,
            };
            let options = ResampleOptions {
                reducing_gap: case.reducing_gap,
                reduce_cache: None,
            };

            let output = resample_rgba(
                &source,
                region,
                case.target.width,
                case.target.height,
                options,
            )
            .unwrap();

            assert_eq!(output.width(), case.target.width, "{}", case.name);
            assert_eq!(output.height(), case.target.height, "{}", case.name);
            assert_eq!(output.rgba(), case.expected, "{}", case.name);
        }
    }

    #[test]
    fn returns_the_source_pixels_unchanged_at_1_to_1() {
        let input = pattern(9, 7, false);
        let whole = Rect {
            x: 0.0,
            y: 0.0,
            width: 9.0,
            height: 7.0,
        };

        let output = resample_rgba(&input, whole, 9, 7, ResampleOptions::default()).unwrap();

        assert_eq!(output, input);
    }
}
