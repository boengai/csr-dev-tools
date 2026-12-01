//! The differential test: `resample_rgba` and `resample_prepared` against the
//! bytes React's `resample.ts` gave in Node, over small random RGBA images,
//! sizes, boxes and reducing gaps (and the refusals). `data/corpus.mjs` writes
//! `data/corpus.json`. An image is made from its seed by [`image`], the twin of
//! the generator in `corpus.mjs`; the two must stay the same.
//!
//! There is no intentional difference: every case is equal byte for byte.

#[cfg(test)]
mod spec {
    use std::fmt::Write;

    use logic_resample::{
        Rect, ReduceCache, ResampleError, ResampleOptions, RgbaPixels, prepare, resample_prepared,
        resample_rgba,
    };
    use serde::Deserialize;

    /// mulberry32, over u32.
    struct Generator(u32);

    impl Generator {
        fn next(&mut self) -> u32 {
            self.0 = self.0.wrapping_add(0x6d2b_79f5);
            let mut t = self.0;
            t = (t ^ (t >> 15)).wrapping_mul(t | 0x01);
            t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 0x3d));
            t ^ (t >> 14)
        }

        fn byte(&mut self) -> u8 {
            (self.next() >> 24) as u8
        }
    }

    fn alpha(mode: &str, generator: &mut Generator) -> u8 {
        if mode == "opaque" {
            return 255;
        }
        let v = generator.byte();
        match mode {
            "alpha" => v,
            "sparse" if v < 64 => 0,
            "sparse" if v < 96 => v,
            "sparse" => 255,
            "nearOpaque" => 250 + v % 6,
            _ => panic!("unknown mode {mode}"),
        }
    }

    fn image(seed: u32, mode: &str, width: u32, height: u32) -> RgbaPixels {
        let mut generator = Generator(seed);
        let mut data = Vec::new();
        for _ in 0..width * height {
            let r = generator.byte();
            let g = generator.byte();
            let b = generator.byte();
            data.extend([r, g, b, alpha(mode, &mut generator)]);
        }
        RgbaPixels::new(width, height, data).unwrap()
    }

    fn hex(bytes: &[u8]) -> String {
        bytes.iter().fold(String::new(), |mut text, byte| {
            write!(text, "{byte:02x}").unwrap();
            text
        })
    }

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

    impl From<&BoxEdges> for Rect {
        fn from(edges: &BoxEdges) -> Self {
            Self {
                x: edges.x,
                y: edges.y,
                width: edges.width,
                height: edges.height,
            }
        }
    }

    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Case {
        seed: u32,
        mode: String,
        source: Dimensions,
        #[serde(rename = "box")]
        region: BoxEdges,
        target: Dimensions,
        #[serde(default)]
        reducing_gap: Option<f64>,
        expected: Expected,
    }

    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    enum Expected {
        Ok(String),
        Error(String),
    }

    #[derive(Deserialize)]
    struct Shared {
        seed: u32,
        mode: String,
        source: Dimensions,
        runs: Vec<Run>,
    }

    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Run {
        #[serde(rename = "box")]
        region: BoxEdges,
        target: Dimensions,
        #[serde(default)]
        reducing_gap: Option<f64>,
        expected: String,
    }

    #[derive(Deserialize)]
    struct Corpus {
        cases: Vec<Case>,
        shared: Vec<Shared>,
    }

    fn corpus() -> Corpus {
        serde_json::from_str(include_str!("data/corpus.json")).unwrap()
    }

    #[test]
    fn every_case_gives_react_s_bytes_or_react_s_refusal() {
        let corpus = corpus();
        assert!(corpus.cases.len() >= 150, "the corpus lost its cases");
        for (n, case) in corpus.cases.iter().enumerate() {
            let source = image(case.seed, &case.mode, case.source.width, case.source.height);
            let options = ResampleOptions {
                reducing_gap: case.reducing_gap,
                reduce_cache: None,
            };

            let output = resample_rgba(
                &source,
                (&case.region).into(),
                case.target.width,
                case.target.height,
                options,
            );

            match (&case.expected, output) {
                (Expected::Ok(expected), Ok(output)) => {
                    assert_eq!(hex(output.rgba()), *expected, "case {n}");
                }
                (Expected::Error(kind), Err(error)) => {
                    let expected = match kind.as_str() {
                        "size" => ResampleError::InvalidSize,
                        "gap" => ResampleError::InvalidReducingGap,
                        _ => ResampleError::InvalidBox,
                    };
                    assert_eq!(error, expected, "case {n}");
                }
                (_, output) => panic!("case {n}: React and Rust disagree: {output:?}"),
            }
        }
    }

    #[test]
    fn the_corpus_holds_every_kind_of_input() {
        let cases = corpus().cases;
        let refused = cases
            .iter()
            .filter(|c| matches!(c.expected, Expected::Error(_)));
        assert!(refused.count() >= 10);
        for mode in ["opaque", "alpha", "sparse", "nearOpaque"] {
            assert!(cases.iter().any(|c| c.mode == mode), "{mode}");
        }
        assert!(cases.iter().any(|c| c.reducing_gap.is_none()));
        assert!(
            cases
                .iter()
                .any(|c| c.reducing_gap.is_some_and(|gap| gap >= 3.0))
        );
    }

    #[test]
    fn one_prepared_source_resampled_many_times_shares_its_reductions() {
        for shared in corpus().shared {
            let source = image(
                shared.seed,
                &shared.mode,
                shared.source.width,
                shared.source.height,
            );
            let prepared = prepare(source);
            let mut cache = ReduceCache::new();
            for (n, run) in shared.runs.iter().enumerate() {
                let options = ResampleOptions {
                    reducing_gap: run.reducing_gap,
                    reduce_cache: Some(&mut cache),
                };
                let output = resample_prepared(
                    &prepared,
                    (&run.region).into(),
                    run.target.width,
                    run.target.height,
                    options,
                )
                .unwrap();
                assert_eq!(hex(output.rgba()), run.expected, "{} run {n}", shared.seed);

                // The same call without a cache gives the same bytes.
                let uncached = resample_prepared(
                    &prepared,
                    (&run.region).into(),
                    run.target.width,
                    run.target.height,
                    ResampleOptions {
                        reducing_gap: run.reducing_gap,
                        reduce_cache: None,
                    },
                )
                .unwrap();
                assert_eq!(output, uncached);
            }
            // The eight runs repeat two reductions, and one of them reduces nothing.
            assert!((3..=5).contains(&cache.len()), "{} reductions", cache.len());
        }
    }
}
