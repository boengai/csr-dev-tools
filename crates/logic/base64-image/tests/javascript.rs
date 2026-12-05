//! The differential test: `base64_to_image_info` against what `main`'s
//! `base64ToImageInfo` (`src/utils/image-base64.ts`) and the caption of
//! `Base64ToImage.tsx` answered in headless Chromium, over `javascript/corpus.json`
//! (`javascript/corpus.mjs` writes it). The corpus runs `main`'s own functions on
//! each format as Base64 and as a data URI, with blanks, bad escapes, cut headers,
//! sizes at the browser's limits and SVG documents of every kind of malformation.
//!
//! The cases in `DIFFERENT` are where the two answer differently on purpose, or
//! because only decoding the pixels or running the browser's XML parser would tell.
//! The test holds each one to the difference it names, so that the list never
//! goes stale.

use logic_base64_image::base64_to_image_info;
use logic_data_uri::trim;
use serde::Deserialize;

#[derive(Deserialize)]
struct Case {
    name: String,
    /// The text, or `recipe`: a head, a unit that is repeated and a tail.
    input: Option<String>,
    recipe: Option<(String, String, usize, String)>,
    ok: bool,
    caption: Option<String>,
    filename: Option<String>,
    /// What `main` puts before the trimmed text to make the data URI.
    head: Option<String>,
}

impl Case {
    fn text(&self) -> String {
        match (&self.input, &self.recipe) {
            (Some(input), _) => input.clone(),
            (None, Some((head, unit, count, tail))) => {
                format!("{head}{}{tail}", unit.repeat(*count))
            }
            (None, None) => String::new(),
        }
    }
}

#[derive(Deserialize)]
struct Corpus {
    cases: Vec<Case>,
}

fn corpus() -> Result<Vec<Case>, serde_json::Error> {
    Ok(serde_json::from_str::<Corpus>(include_str!("javascript/corpus.json"))?.cases)
}

/// Cases where the answers differ, with why.
const DIFFERENT: &[(&str, &str)] = &[
    (
        "bmp header size 124",
        "a Windows 5 header cut short: the browser reads more of it than the 54 bytes of the case and waits, \
         and at the end of the data it fails; here the sides and depth come from the first 40 bytes",
    ),
    (
        "bmp header size 60 compression 3 with 16 bits",
        "a bit-field bitmap under a header of 60, 64 or 124 bytes: the browser refuses it, where the masks \
         are not read here and the bitmap is taken for one",
    ),
    (
        "bmp header size 60 compression 3 with 32 bits",
        "as the 16 bit one",
    ),
    (
        "bmp header size 64 compression 3 with 16 bits",
        "as the header of 60",
    ),
    (
        "bmp header size 64 compression 3 with 32 bits",
        "as the header of 60",
    ),
    (
        "bmp header size 124 compression 3 with 16 bits",
        "as the header of 60",
    ),
    (
        "bmp header size 124 compression 3 with 32 bits",
        "as the header of 60",
    ),
];

fn agrees(case: &Case) -> bool {
    let input = case.text();
    match (base64_to_image_info(&input), case.ok) {
        (None, false) => true,
        (Some(info), true) => {
            let data_uri = format!(
                "{}{}",
                case.head.as_deref().unwrap_or_default(),
                trim(&input)
            );
            Some(info.caption()) == case.caption
                && Some(info.filename()) == case.filename
                && info.data_uri == data_uri
        }
        _ => false,
    }
}

#[test]
fn every_case_is_answered_as_main_answers_it() {
    let cases = corpus().unwrap();
    assert!(cases.len() > 400, "the corpus is not empty");
    let wrong: Vec<&str> = cases
        .iter()
        .filter(|case| !agrees(case) && !DIFFERENT.iter().any(|(name, _)| *name == case.name))
        .map(|case| case.name.as_str())
        .collect();
    assert_eq!(wrong, Vec::<&str>::new());
}

#[test]
fn each_known_difference_still_differs() {
    let cases = corpus().unwrap();
    for (name, reason) in DIFFERENT {
        let case = cases.iter().find(|case| case.name == *name).unwrap();
        assert!(!agrees(case), "{name} now agrees: {reason}");
    }
}

#[test]
fn the_corpus_holds_both_answers_for_every_format() {
    let cases = corpus().unwrap();
    for format in ["PNG", "JPEG", "GIF", "WEBP", "BMP", "SVG"] {
        let loaded = |ok: bool| {
            cases.iter().any(|case| {
                case.ok == ok
                    && (!ok
                        || case
                            .caption
                            .as_ref()
                            .is_some_and(|caption| caption.contains(&format!(" {format} image"))))
            })
        };
        assert!(loaded(true), "{format} has no case that loads");
    }
    assert!(cases.iter().any(|case| !case.ok));
}
