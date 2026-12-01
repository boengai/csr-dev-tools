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
        pathname: pathname(input, &url),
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

/// The `pathname` getter, where the `url` crate (2.5.9) departs from the
/// standard in two places:
///
/// - An opaque path's last space before a query or fragment is written `%20`
///   (`sc:abc ?x` has `abc%20`). The crate keeps it a space. Only that space
///   can end the path: the input's trailing spaces are trimmed, and a path
///   that is not opaque writes every space `%20`.
/// - A `file:` path keeps its leading empty segments (`file:////server/share`
///   has `//server/share`). The crate drops them, as the standard once did.
///   [`file_pathname`] reads them back.
fn pathname(input: &str, url: &Url) -> String {
    let pathname = quirks::pathname(url);
    if url.scheme() == "file" {
        return file_pathname(input, pathname);
    }
    match pathname.strip_suffix(' ') {
        Some(kept) => format!("{kept}%20"),
        None => pathname.to_owned(),
    }
}

/// A `file:` URL's path with its leading empty segments, given `parsed`, the
/// crate's pathname without them. The same URL under a non-special scheme
/// keeps them, and reads its path by the same rules, apart from three:
/// backslashes, written as slashes here, with tabs and newlines dropped as the
/// parser drops them; a path that does not start with a slash, which is
/// opaque there, so one is added; and Windows drive letters,
/// which `file:` keeps from `..`. A reading that differs from `parsed` other
/// than in its leading slashes is one of those, and `parsed` stands.
fn file_pathname(input: &str, parsed: &str) -> String {
    let after_scheme = input.split_once(':').map_or("", |(_, rest)| rest);
    // As the parser does, with tabs and newlines gone, so they hide no slash.
    let mut path: String = after_scheme
        .chars()
        .filter(|c| !matches!(c, '\t' | '\n' | '\r'))
        .map(|c| if c == '\\' { '/' } else { c })
        .collect();
    if !path.starts_with('/') {
        path.insert(0, '/');
    }
    match Url::parse(&format!("x:{path}")) {
        Ok(url)
            if url.path().starts_with('/')
                && url.path().trim_start_matches('/') == parsed.trim_start_matches('/') =>
        {
            url.path().to_owned()
        }
        _ => parsed.to_owned(),
    }
}

#[cfg(test)]
mod tests;
