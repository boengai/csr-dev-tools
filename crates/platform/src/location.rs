//! The page's URL query, read as `main` reads it:
//! `new URLSearchParams(window.location.search).get(name)`.
//!
//! The query is read from the address bar as it is at the call. The router
//! writes the path alone when the app moves to another route (`app`'s
//! `PathHistory`), so a route reached without a reload has no query, as it has
//! none in React.

use crate::Error;

/// The first parameter of the query named `name`, decoded as
/// `URLSearchParams.get` does, or `None` when there is none. `?mode` has the
/// value `""`, as `URLSearchParams` gives it. A page with no `window` is
/// [`Error::Unsupported`], and so is the host.
pub fn query_param(name: &str) -> Result<Option<String>, Error> {
    #[cfg(target_arch = "wasm32")]
    {
        let search = crate::globals::window()?
            .location()
            .search()
            .map_err(Error::thrown("Location.search"))?;
        Ok(param(&search, name))
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = name;
        Err(Error::Unsupported)
    }
}

/// The first parameter named `name` in `search`, a `location.search`: empty,
/// or a query that starts with `?`. This is the `application/x-www-form-urlencoded`
/// parser that `URLSearchParams` runs: `&` separates parameters and an empty
/// one is skipped, the first `=` splits a name from its value, `+` is a space,
/// and `%XX` is a byte, kept as typed when it is not a hex pair. The bytes are
/// read as UTF-8 with each bad sequence a `U+FFFD`, and a byte-order mark kept
/// (the standard's "UTF-8 decode without BOM").
#[cfg(any(target_arch = "wasm32", test))]
fn param(search: &str, name: &str) -> Option<String> {
    let query = search.strip_prefix('?').unwrap_or(search);
    query
        .split('&')
        .filter(|parameter| !parameter.is_empty())
        .map(|parameter| parameter.split_once('=').unwrap_or((parameter, "")))
        .find(|(key, _)| decode(key) == name)
        .map(|(_, value)| decode(value))
}

#[cfg(any(target_arch = "wasm32", test))]
fn decode(component: &str) -> String {
    let mut bytes = Vec::with_capacity(component.len());
    let mut rest = component.bytes();
    while let Some(byte) = rest.next() {
        match byte {
            b'+' => bytes.push(b' '),
            b'%' => {
                let mut ahead = rest.clone();
                let pair = ahead
                    .next()
                    .and_then(hex_digit)
                    .zip(ahead.next().and_then(hex_digit));
                match pair {
                    Some((high, low)) => {
                        bytes.push(high * 16 + low);
                        rest = ahead;
                    }
                    None => bytes.push(byte),
                }
            }
            _ => bytes.push(byte),
        }
    }
    String::from_utf8_lossy(&bytes).into_owned()
}

#[cfg(any(target_arch = "wasm32", test))]
fn hex_digit(byte: u8) -> Option<u8> {
    char::from(byte)
        .to_digit(16)
        .and_then(|digit| u8::try_from(digit).ok())
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    #[test]
    fn reading_is_unsupported_on_the_host() {
        assert_eq!(query_param("mode"), Err(Error::Unsupported));
    }

    #[test]
    fn a_parameter_is_read_with_or_without_the_question_mark() {
        assert_eq!(param("?mode=yaml", "mode").as_deref(), Some("yaml"));
        assert_eq!(param("mode=yaml", "mode").as_deref(), Some("yaml"));
    }

    #[test]
    fn a_missing_parameter_is_none() {
        assert_eq!(param("", "mode"), None);
        assert_eq!(param("?", "mode"), None);
        assert_eq!(param("?other=1", "mode"), None);
        assert_eq!(param("?modes=1&xmode=2", "mode"), None);
    }

    #[test]
    fn the_first_of_repeated_parameters_wins() {
        assert_eq!(param("?mode=a&mode=b", "mode").as_deref(), Some("a"));
    }

    #[test]
    fn a_parameter_among_others_is_found() {
        assert_eq!(param("?a=1&mode=b&c=3", "mode").as_deref(), Some("b"));
    }

    #[test]
    fn empty_parameters_are_skipped() {
        assert_eq!(param("?&&mode=a", "mode").as_deref(), Some("a"));
        assert_eq!(param("?mode=a&&", "mode").as_deref(), Some("a"));
    }

    #[test]
    fn a_name_with_no_value_is_empty() {
        assert_eq!(param("?mode", "mode").as_deref(), Some(""));
        assert_eq!(param("?mode=", "mode").as_deref(), Some(""));
        assert_eq!(param("?mode&mode=a", "mode").as_deref(), Some(""));
    }

    #[test]
    fn the_first_equals_sign_splits_the_value() {
        assert_eq!(param("?mode=a=b", "mode").as_deref(), Some("a=b"));
        assert_eq!(param("?=x&mode=a", "mode").as_deref(), Some("a"));
    }

    #[test]
    fn a_plus_is_a_space() {
        assert_eq!(param("?mode=a+b", "mode").as_deref(), Some("a b"));
        assert_eq!(param("?mode=a%2Bb", "mode").as_deref(), Some("a+b"));
    }

    #[test]
    fn percent_escapes_are_decoded() {
        assert_eq!(
            param("?mode=yaml%2Dto%2djson", "mode").as_deref(),
            Some("yaml-to-json")
        );
        assert_eq!(param("?mode=%E2%86%92", "mode").as_deref(), Some("→"));
        assert_eq!(param("?mode=%26%3D%23", "mode").as_deref(), Some("&=#"));
    }

    #[test]
    fn a_name_is_decoded_too() {
        assert_eq!(param("?mo%64e=a", "mode").as_deref(), Some("a"));
        assert_eq!(param("?mo+de=a", "mo de").as_deref(), Some("a"));
    }

    #[test]
    fn an_escape_that_is_not_a_hex_pair_is_kept() {
        assert_eq!(param("?mode=100%", "mode").as_deref(), Some("100%"));
        assert_eq!(param("?mode=%zz", "mode").as_deref(), Some("%zz"));
        assert_eq!(param("?mode=%4", "mode").as_deref(), Some("%4"));
        assert_eq!(param("?mode=%4z", "mode").as_deref(), Some("%4z"));
        assert_eq!(param("?mode=%%41", "mode").as_deref(), Some("%A"));
    }

    #[test]
    fn an_escape_is_decoded_once() {
        assert_eq!(param("?mode=%2541", "mode").as_deref(), Some("%41"));
    }

    #[test]
    fn bytes_that_are_not_utf8_become_replacement_characters() {
        assert_eq!(param("?mode=%FF", "mode").as_deref(), Some("\u{fffd}"));
        assert_eq!(
            param("?mode=a%E2%86b", "mode").as_deref(),
            Some("a\u{fffd}b")
        );
    }

    #[test]
    fn a_byte_order_mark_is_kept() {
        assert_eq!(
            param("?mode=%EF%BB%BFyaml", "mode").as_deref(),
            Some("\u{feff}yaml")
        );
        assert_eq!(
            param("?mode=%EF%BB%BF", "mode").as_deref(),
            Some("\u{feff}")
        );
        // A mark at the start of a name makes it another name.
        assert_eq!(
            param("?%EF%BB%BFmode=a&mode=b", "mode").as_deref(),
            Some("b")
        );
    }
}
