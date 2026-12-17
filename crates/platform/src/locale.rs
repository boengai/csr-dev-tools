//! How the browser orders text: `String.prototype.localeCompare`, as `main`'s
//! `sortAndProcessText` calls it. Its order depends on the browser's locale and
//! its ICU data, so a Tool that must give the same output asks the browser
//! (ADR-0033 §5), and its logic takes the comparison as a closure.

use std::cmp::Ordering;

use crate::Error;

/// How `a` orders against `b` in the page's default locale: what
/// `a.localeCompare(b)` says, with no locale and no options. Two strings it
/// calls equal need not be the same string ("a" and "a" with a soft hyphen
/// are). The host has no locale data, so it is [`Error::Unsupported`]: a Tool
/// that needs an order there, for its native tests, uses its own.
pub fn compare(a: &str, b: &str) -> Result<Ordering, Error> {
    #[cfg(target_arch = "wasm32")]
    {
        use wasm_bindgen::JsCast;
        // `undefined` for the locales and the options, not an empty array and
        // an empty object: V8 sorts by its cached default collator only when
        // both are absent, and the difference is a hundred times on a long
        // list. js-sys types them as an `Array` and an `Object`, which this
        // call never reads.
        let absent = wasm_bindgen::JsValue::UNDEFINED;
        let order = js_sys::JsString::from(a).locale_compare(
            b,
            absent.unchecked_ref(),
            absent.unchecked_ref(),
        );
        Ok(ordering(order))
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (a, b);
        Err(Error::Unsupported)
    }
}

/// The sign of the number `localeCompare` returns: the specification says
/// only that it is negative, zero or positive.
#[cfg(any(target_arch = "wasm32", test))]
fn ordering(order: i32) -> Ordering {
    order.cmp(&0)
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    #[test]
    fn comparing_is_unsupported_on_the_host() {
        assert_eq!(compare("a", "b"), Err(Error::Unsupported));
    }

    /// `localeCompare` says "negative, zero or positive", and Chromium says
    /// -1, 0 or 1, but nothing promises it.
    #[test]
    fn any_negative_number_is_less_and_any_positive_one_is_greater() {
        assert_eq!(ordering(-1), Ordering::Less);
        assert_eq!(ordering(i32::MIN), Ordering::Less);
        assert_eq!(ordering(0), Ordering::Equal);
        assert_eq!(ordering(1), Ordering::Greater);
        assert_eq!(ordering(i32::MAX), Ordering::Greater);
    }
}
