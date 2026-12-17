//! The Tool's entry.

use super::*;

#[test]
fn the_entry_returns_the_custom_frames_view() {
    assert!(CssBorderRadiusGeneratorEntry(()).into_element().is_ok());
}
