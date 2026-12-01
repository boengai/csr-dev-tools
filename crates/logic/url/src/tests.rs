//! One test per case of React's `src/utils/url-parse.spec.ts` on `main`, with
//! the same input and expected output. The browser's own answers for many more
//! inputs are in `tests/whatwg.rs`.

use super::*;

fn parts(input: &str) -> UrlParts {
    parse_url(input).unwrap_or_else(|InvalidUrl| panic!("{input:?} did not parse"))
}

fn param(key: &str, value: &str) -> UrlParam {
    UrlParam {
        key: key.to_owned(),
        value: value.to_owned(),
    }
}

const INVALID: &str = "Invalid URL — enter a fully qualified URL (e.g., https://example.com)";

#[test]
fn parses_full_url() {
    let result = parts("https://example.com:8080/path?key=value#section");
    assert_eq!(result.protocol, "https:");
    assert_eq!(result.hostname, "example.com");
    assert_eq!(result.port, "8080");
    assert_eq!(result.pathname, "/path");
    assert_eq!(result.hash, "#section");
    assert_eq!(result.search, "?key=value");
    assert_eq!(result.search_params, [param("key", "value")]);
}

#[test]
fn parses_url_without_port() {
    let result = parts("https://example.com/path");
    assert_eq!(result.port, "");
    assert_eq!(result.hostname, "example.com");
}

#[test]
fn parses_url_without_query_params() {
    assert_eq!(parts("https://example.com/path").search_params, []);
}

#[test]
fn parses_url_without_hash() {
    assert_eq!(parts("https://example.com/path").hash, "");
}

#[test]
fn parses_multiple_query_params() {
    let result = parts("https://example.com?a=1&b=2&c=3");
    assert_eq!(result.search_params.len(), 3);
    assert_eq!(result.search_params[0], param("a", "1"));
    assert_eq!(result.search_params[2], param("c", "3"));
}

#[test]
fn handles_encoded_query_params() {
    let result = parts("https://example.com?name=hello%20world");
    assert_eq!(result.search_params[0].value, "hello world");
}

#[test]
fn returns_error_for_invalid_url() {
    assert_eq!(parse_url("not a url"), Err(InvalidUrl));
    assert_eq!(InvalidUrl.to_string(), INVALID);
}

#[test]
fn returns_error_for_empty_string() {
    assert_eq!(parse_url(""), Err(InvalidUrl));
}

#[test]
fn parses_url_with_only_protocol_and_host() {
    let result = parts("https://example.com");
    assert_eq!(result.protocol, "https:");
    assert_eq!(result.hostname, "example.com");
    assert_eq!(result.pathname, "/");
}

/// React's case checks that `error` is unset on success; here success is
/// the `Ok` variant.
#[test]
fn handles_no_error_field_on_success() {
    assert!(parse_url("https://example.com").is_ok());
}
