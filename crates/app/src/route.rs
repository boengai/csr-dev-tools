//! The routes: `/` and `/tools/<key>`. The enum sits in a module of its own so
//! the expectation below covers only what its derive generates.
#![expect(
    unreachable_code,
    reason = "dioxus-router 0.7.10's derive writes unreachable code for each String segment here, dynamic and catch-all; static routes get none"
)]

use dioxus::prelude::*;

use crate::frame::Frame;
use crate::home::Home;
use crate::pages::{NotFound, Tool};

/// One route holds every Tool, and the segment is looked up when it renders:
/// `ported_tools!` takes keys as strings, so it cannot make a variant per Tool.
#[derive(Clone, Debug, PartialEq, Routable)]
pub(crate) enum Route {
    #[layout(Frame)]
    #[route("/")]
    Home {},
    #[route("/tools/:slug")]
    Tool { slug: String },
    #[route("/:..segments")]
    NotFound { segments: Vec<String> },
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(url: &str) -> Route {
        url.parse().unwrap()
    }

    #[test]
    fn the_root_is_home() {
        assert_eq!(parse("/"), Route::Home {});
    }

    /// The static host serves a stamped page at its trailing-slash URL.
    #[test]
    fn a_tool_url_parses_with_and_without_its_trailing_slash() {
        for url in ["/tools/url-parser", "/tools/url-parser/"] {
            assert_eq!(
                parse(url),
                Route::Tool {
                    slug: "url-parser".to_owned()
                },
                "{url}"
            );
        }
    }

    #[test]
    fn any_other_path_is_not_found() {
        for url in ["/tools", "/tools/", "/about", "/tools/url-parser/more"] {
            assert!(matches!(parse(url), Route::NotFound { .. }), "{url}");
        }
    }
}
