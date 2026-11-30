//! A URL's parts, read as the browser's WHATWG `URL` reads them (React's
//! `parseUrl`, `src/utils/url-parse.ts` on `main`). The `url` crate implements
//! the same standard, and its `quirks` getters are the `URL` getters, so
//! `''` stands for a part the URL leaves out (ADR-0033 §5).

use std::fmt;

use url::{Url, quirks};

/// The parts of a URL, each as the `URL` getter of the same name returns it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UrlParts {
    /// The scheme and its colon: `https:`.
    pub protocol: String,
    pub hostname: String,
    /// `''` when the URL leaves the port out or gives its scheme's default.
    pub port: String,
    pub pathname: String,
    /// `''`, or the query with its `?`.
    pub search: String,
    /// `''`, or the fragment with its `#`.
    pub hash: String,
    /// The query's `key=value` pairs, decoded as `URLSearchParams` decodes
    /// them, in order and with repeats.
    pub search_params: Vec<UrlParam>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UrlParam {
    pub key: String,
    pub value: String,
}

/// The input is not an absolute URL.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InvalidUrl;

impl fmt::Display for InvalidUrl {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Invalid URL — enter a fully qualified URL (e.g., https://example.com)")
    }
}

impl std::error::Error for InvalidUrl {}

/// Parses `input` as `new URL(input)` does, with no base.
pub fn parse_url(input: &str) -> Result<UrlParts, InvalidUrl> {
    let url = Url::parse(input).map_err(|_| InvalidUrl)?;
    Ok(UrlParts {
        protocol: quirks::protocol(&url).to_owned(),
        hostname: quirks::hostname(&url).to_owned(),
        port: quirks::port(&url).to_owned(),
        pathname: quirks::pathname(&url).to_owned(),
        search: quirks::search(&url).to_owned(),
        hash: quirks::hash(&url).to_owned(),
        search_params: url
            .query_pairs()
            .map(|(key, value)| UrlParam {
                key: key.into_owned(),
                value: value.into_owned(),
            })
            .collect(),
    })
}

#[cfg(test)]
mod tests;
