//! The browser's `navigator`: the user agent string, as `main`'s
//! `UserAgentParser.tsx` reads it for "Use my UA".

use crate::Error;

/// The browser's own user agent string (`navigator.userAgent`), as it
/// reports itself. It is `Unsupported` where there is no browser.
pub fn user_agent() -> Result<String, Error> {
    #[cfg(target_arch = "wasm32")]
    {
        crate::globals::window()?
            .navigator()
            .user_agent()
            .map_err(Error::thrown("Navigator.userAgent"))
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        Err(Error::Unsupported)
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    #[test]
    fn the_user_agent_is_unsupported_on_the_host() {
        assert_eq!(user_agent(), Err(Error::Unsupported));
    }
}
