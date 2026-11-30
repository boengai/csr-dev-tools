//! The differential test ADR-0033 §5 asks of a built-in that a Tool shows:
//! `parse_url` against what WHATWG `URL` answered, over the corpus in
//! `whatwg/corpus.json`.
//! `whatwg/corpus.mjs` writes the corpus with Node, and its `answers` can be
//! run in a browser to check that the browser agrees.

use logic_url::{InvalidUrl, UrlParam, UrlParts, parse_url};
use serde::Deserialize;

#[derive(Deserialize)]
struct Corpus {
    urls: Vec<Answer>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Answer {
    Parts {
        input: String,
        protocol: String,
        hostname: String,
        port: String,
        pathname: String,
        search: String,
        hash: String,
        params: Vec<(String, String)>,
    },
    Invalid {
        input: String,
        #[expect(dead_code, reason = "marks the answer as `new URL` throwing")]
        error: bool,
    },
}

#[test]
fn every_url_parses_as_the_browser_parses_it() {
    let corpus: Corpus = serde_json::from_str(include_str!("whatwg/corpus.json")).unwrap();
    let urls = corpus.urls;
    assert!(urls.len() > 70, "the corpus lost its URLs");
    for answer in urls {
        let (input, expected) = match answer {
            Answer::Parts {
                input,
                protocol,
                hostname,
                port,
                pathname,
                search,
                hash,
                params,
            } => {
                let search_params = params
                    .into_iter()
                    .map(|(key, value)| UrlParam { key, value })
                    .collect();
                let parts = UrlParts {
                    protocol,
                    hostname,
                    port,
                    pathname,
                    search,
                    hash,
                    search_params,
                };
                (input, Ok(parts))
            }
            Answer::Invalid { input, .. } => (input, Err(InvalidUrl)),
        };
        assert_eq!(parse_url(&input), expected, "{input:?}");
    }
}

/// Where the `url` crate still departs from the standard and `logic-url`
/// leaves it: `URL` gives `/C://x`, the drive letter written `C:` though no
/// `..` pops it. Pinned, so that a crate release that fixes it shows here.
#[test]
fn the_crates_one_known_departure_stands() {
    assert_eq!(parse_url("file:///C|/../..//x").unwrap().pathname, "/C|//x");
}
