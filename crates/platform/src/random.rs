//! Random bytes: `crypto.getRandomValues`, as `main`'s `generatePassword`
//! calls it.

use crate::Error;

/// The most bytes one `getRandomValues` call takes. A longer buffer throws a
/// `QuotaExceededError`.
#[cfg(any(target_arch = "wasm32", test))]
const MOST_PER_CALL: usize = 65_536;

/// Fills `bytes` with cryptographically strong random bytes
/// (`crypto.getRandomValues`). A buffer longer than the browser takes in one
/// call is filled in several. A page with no `crypto` is
/// [`Error::Unsupported`], as is the host.
pub fn fill(bytes: &mut [u8]) -> Result<(), Error> {
    #[cfg(target_arch = "wasm32")]
    {
        let crypto = crypto()?;
        in_calls(bytes, |part| {
            crypto
                .get_random_values_with_u8_array(part)
                .map(drop)
                .map_err(Error::thrown("Crypto.getRandomValues"))
        })
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = bytes;
        Err(Error::Unsupported)
    }
}

/// `window.crypto`. web-sys types it as always there, so a page without one
/// would be called through `undefined` and throw, as `navigator.clipboard` would.
#[cfg(target_arch = "wasm32")]
fn crypto() -> Result<web_sys::Crypto, Error> {
    use wasm_bindgen::JsCast;
    let window = crate::globals::window()?;
    js_sys::Reflect::get(&window, &"crypto".into())
        .ok()
        .and_then(|crypto| crypto.dyn_into().ok())
        .ok_or(Error::Unsupported)
}

/// Hands `bytes` to `call` in parts of at most [`MOST_PER_CALL`], and stops at
/// the first one that fails.
#[cfg(any(target_arch = "wasm32", test))]
fn in_calls(
    bytes: &mut [u8],
    mut call: impl FnMut(&mut [u8]) -> Result<(), Error>,
) -> Result<(), Error> {
    bytes.chunks_mut(MOST_PER_CALL).try_for_each(&mut call)
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    #[test]
    fn filling_is_unsupported_on_the_host() {
        let mut bytes = [0_u8; 4];
        assert_eq!(fill(&mut bytes), Err(Error::Unsupported));
        assert_eq!(bytes, [0; 4], "nothing is written");
    }

    #[test]
    fn a_long_buffer_is_filled_in_parts_the_browser_takes() {
        let mut bytes = vec![0_u8; MOST_PER_CALL * 2 + 1];
        let mut sizes = Vec::new();
        let result = in_calls(&mut bytes, |part| {
            sizes.push(part.len());
            part.fill(1);
            Ok(())
        });
        assert_eq!(result, Ok(()));
        assert_eq!(sizes, [MOST_PER_CALL, MOST_PER_CALL, 1]);
        assert!(bytes.iter().all(|&byte| byte == 1), "every byte is filled");
    }

    #[test]
    fn a_buffer_the_browser_takes_whole_is_one_call() {
        let mut bytes = vec![0_u8; MOST_PER_CALL];
        let mut calls = 0;
        in_calls(&mut bytes, |_| {
            calls += 1;
            Ok(())
        })
        .unwrap();
        assert_eq!(calls, 1);
    }

    #[test]
    fn an_empty_buffer_makes_no_call() {
        let mut calls = 0;
        in_calls(&mut [], |_| {
            calls += 1;
            Ok(())
        })
        .unwrap();
        assert_eq!(calls, 0);
    }

    #[test]
    fn the_first_refusal_stops_the_rest() {
        let mut bytes = vec![0_u8; MOST_PER_CALL * 3];
        let mut calls = 0;
        let result = in_calls(&mut bytes, |_| {
            calls += 1;
            Err(Error::Unsupported)
        });
        assert_eq!(result, Err(Error::Unsupported));
        assert_eq!(calls, 1);
    }
}
