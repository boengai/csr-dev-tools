//! The differential test for the tags and the domain: each against what
//! `main`'s `generateOgMetaTags` (`src/utils/og-tags.ts`) and `getDomain`
//! (`OgPreview.tsx`) answered in Node, over `javascript/corpus.json`.
//! `javascript/corpus.mjs` writes the corpus, running `main`'s own `og-tags.ts`.
//! It covers where JavaScript's `replace` and `URL` differ from Rust's: markup
//! and entities in a value, controls, code points past U+FFFF, and URLs of every
//! kind (hosts that are IPv4, IPv6, IDN, empty or invalid, schemes with no
//! host, text that is no URL at all).

#![cfg(test)]

use logic_og_preview::{Config, domain, meta_tags};
use serde::Deserialize;

#[derive(Deserialize)]
struct Fields {
    description: String,
    image: String,
    #[serde(rename = "siteName")]
    site_name: String,
    title: String,
    url: String,
}

#[derive(Deserialize)]
struct Tags {
    config: Fields,
    tags: String,
}

#[derive(Deserialize)]
struct Domain {
    url: String,
    domain: String,
}

#[derive(Deserialize)]
struct Corpus {
    tags: Vec<Tags>,
    domains: Vec<Domain>,
}

fn corpus() -> Corpus {
    serde_json::from_str(include_str!("javascript/corpus.json")).unwrap()
}

#[test]
fn every_form_gets_the_tags_main_writes() {
    let corpus = corpus();
    assert!(corpus.tags.len() > 1000, "the corpus lost its forms");
    for case in corpus.tags {
        let fields = case.config;
        let config = Config {
            description: fields.description,
            image: fields.image,
            site_name: fields.site_name,
            title: fields.title,
            url: fields.url,
        };
        assert_eq!(meta_tags(&config), case.tags, "{config:?}");
    }
}

#[test]
fn every_text_has_the_domain_main_shows() {
    let corpus = corpus();
    assert!(corpus.domains.len() > 300, "the corpus lost its URLs");
    for case in corpus.domains {
        assert_eq!(domain(&case.url), case.domain, "{:?}", case.url);
    }
}
