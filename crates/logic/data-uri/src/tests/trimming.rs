//! What `trim` takes off.

use super::*;

#[test]
fn white_space_is_what_javascript_calls_it() {
    assert_eq!(trim("\u{feff} \u{a0}\t x \n\u{2028}\u{3000}"), "x");
    // The next line is not white space to JavaScript.
    assert_eq!(trim("\u{85}x\u{85}"), "\u{85}x\u{85}");
    // Nor is the Mongolian vowel separator, or a zero width space.
    assert_eq!(trim("\u{180e}x\u{200b}"), "\u{180e}x\u{200b}");
}
