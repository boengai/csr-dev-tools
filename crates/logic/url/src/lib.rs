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

/// A double-dot segment of the input, marked so that the crate keeps it as a
/// segment (written [`UP_WRITTEN`]) and [`resolve_double_dots`] applies it.
const UP: char = '\u{E000}';
const UP_WRITTEN: &str = "%EE%80%80";

/// The `pathname` getter. Beyond the two places [`crate_pathname`] corrects,
/// the `url` crate (2.5.9) departs from the standard over Windows drive
/// letters in two more:
///
/// - `..` never removes a segment like `C:` or `C|`, whatever the scheme and
///   wherever the segment is: `https://example.com/a/C:/../b` has `/a/b`, and
///   the crate gives `/a/C:/b`. The standard keeps only a `file:` path's
///   first segment, and only when it is written `C:`.
/// - A `file:` path's first segment `C|` is written `C:` (`file:///C|/x` has
///   `/C:/x`), which the crate misses after `file:///`.
///
/// So the input is parsed again with each double-dot segment marked, and the
/// marks are applied by the standard's rules. An input that already holds
/// the mark keeps the crate's reading.
fn pathname(input: &str, url: &Url) -> String {
    marked_pathname(input, url).unwrap_or_else(|| crate_pathname(input, url))
}

fn marked_pathname(input: &str, url: &Url) -> Option<String> {
    // The input's own mark would read as a double dot.
    if input.contains(UP) || input.to_ascii_uppercase().contains(UP_WRITTEN) {
        return None;
    }
    let special = matches!(
        url.scheme(),
        "http" | "https" | "ws" | "wss" | "ftp" | "file"
    );
    // A host of `..` would take a mark too, so a reading whose host changed
    // is read again with the first double dot, the host, left as it is.
    let (marked, marked_url) = (0..2).find_map(|kept| {
        let marked = mark_double_dots(input, special, kept);
        let marked_url = Url::parse(&marked).ok()?;
        (marked_url.host() == url.host()).then_some((marked, marked_url))
    })?;
    // An opaque path keeps its dots, and the crate's reading stands.
    let path = crate_pathname(&marked, &marked_url);
    let segments = path.strip_prefix('/')?;
    Some(resolve_double_dots(segments, url.scheme() == "file"))
}

/// The input with each path segment that is a double dot (`..`, or with
/// either dot written `%2e`) replaced by [`UP`]. The input is first trimmed
/// and stripped of tabs and newlines, as the parser does, so they hide no
/// dot. The query and the fragment hold no segments. The text before the
/// first separator holds the scheme and its colon, so is never a double dot.
/// The first `kept` double dots stay.
fn mark_double_dots(input: &str, special: bool, kept: usize) -> String {
    let cleaned: String = input
        .trim_matches(|c: char| c <= ' ')
        .chars()
        .filter(|c| !matches!(c, '\t' | '\n' | '\r'))
        .collect();
    let (path, rest) = cleaned.split_at(cleaned.find(['?', '#']).unwrap_or(cleaned.len()));
    let is_separator = |c: char| c == '/' || (special && c == '\\');
    let mut marked = String::with_capacity(cleaned.len());
    let mut double_dots = 0;
    for piece in path.split_inclusive(is_separator) {
        let segment = piece.trim_end_matches(is_separator);
        let double_dot = matches!(
            segment.to_ascii_lowercase().as_str(),
            ".." | ".%2e" | "%2e." | "%2e%2e"
        );
        if double_dot {
            double_dots += 1;
        }
        match piece.strip_prefix(segment) {
            Some(separator) if double_dot && double_dots > kept => {
                marked.push(UP);
                marked.push_str(separator);
            }
            _ => marked.push_str(piece),
        }
    }
    marked.push_str(rest);
    marked
}

/// `segments` (a path after its first `/`) with each [`UP_WRITTEN`] applied
/// as the standard's path state applies `..`: it removes the last segment
/// but a `file:` path's lone drive letter, and adds an empty one when it ends
/// the path. A `file:` drive letter pushed onto an empty path is written `C:`.
fn resolve_double_dots(segments: &str, file: bool) -> String {
    let segments: Vec<&str> = segments.split('/').collect();
    let last = segments.len() - 1;
    let mut path: Vec<String> = Vec::with_capacity(segments.len());
    for (index, segment) in segments.into_iter().enumerate() {
        if segment == UP_WRITTEN {
            let lone_drive = file && path.len() == 1 && is_normalized_drive_letter(&path[0]);
            if !lone_drive {
                path.pop();
            }
            if index == last {
                path.push(String::new());
            }
        } else if file && path.is_empty() && is_drive_letter(segment) {
            // Its letter and a bar, or a colon already.
            path.push(segment.replace('|', ":"));
        } else {
            path.push(segment.to_owned());
        }
    }
    format!("/{}", path.join("/"))
}

/// `C:` or `C|`: an ASCII letter, then a colon or a vertical bar.
fn is_drive_letter(segment: &str) -> bool {
    let bytes = segment.as_bytes();
    bytes.len() == 2 && bytes[0].is_ascii_alphabetic() && matches!(bytes[1], b':' | b'|')
}

fn is_normalized_drive_letter(segment: &str) -> bool {
    is_drive_letter(segment) && segment.ends_with(':')
}

/// The crate's `pathname` getter, where it departs from the standard in two
/// places besides drive letters ([`pathname`]):
///
/// - An opaque path's last space before a query or fragment is written `%20`
///   (`sc:abc ?x` has `abc%20`). The crate keeps it a space. Only that space
///   can end the path: the input's trailing spaces are trimmed, and a path
///   that is not opaque writes every space `%20`.
/// - A `file:` path keeps its leading empty segments (`file:////server/share`
///   has `//server/share`). The crate drops them, as the standard once did.
///   [`file_pathname`] reads them back.
fn crate_pathname(input: &str, url: &Url) -> String {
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
