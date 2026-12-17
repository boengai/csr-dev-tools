//! What the Tool says of a source and what Optimize makes of it.

use super::*;

#[test]
fn a_source_with_no_press_says_its_size_in_bytes() {
    assert_eq!(size("<svg/>"), "Size: 6 B");
    assert_eq!(size("<svg>é</svg>"), "Size: 13 B");
}

#[test]
fn optimize_makes_the_source_and_says_what_it_saved() {
    let made = optimized("<?xml version=\"1.0\"?>\n<svg>  <!-- a -->  <rect/>  </svg>");
    assert_eq!(made.source, "<svg><rect/></svg>");
    assert_eq!(made.note, "Optimized: 56 B → 18 B (saved 38 bytes (67.9%))");
}

/// The note is for the source Optimize made, so pressing it on an optimized
/// source says nothing was saved.
#[test]
fn optimizing_an_optimized_source_saves_nothing() {
    let made = optimized("<svg><rect/></svg>");
    assert_eq!(made.source, "<svg><rect/></svg>");
    assert_eq!(made.note, "Optimized: 18 B → 18 B (saved 0 bytes (0.0%))");
}
