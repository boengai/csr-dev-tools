//! The browser's console: `console.warn` and `console.error`, for `app`'s log
//! subscriber.

use crate::Error;

/// `console.warn(line)`.
pub fn warn(line: &str) -> Result<(), Error> {
    #[cfg(target_arch = "wasm32")]
    {
        web_sys::console::warn_1(&line.into());
        Ok(())
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = line;
        Err(Error::Unsupported)
    }
}

/// `console.error(line)`.
pub fn error(line: &str) -> Result<(), Error> {
    #[cfg(target_arch = "wasm32")]
    {
        web_sys::console::error_1(&line.into());
        Ok(())
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = line;
        Err(Error::Unsupported)
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    #[test]
    fn writing_is_unsupported_on_the_host() {
        assert_eq!(warn("careful"), Err(Error::Unsupported));
        assert_eq!(error("broke"), Err(Error::Unsupported));
    }
}
