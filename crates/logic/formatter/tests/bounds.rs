//! What a deep input costs. A line is indented by at most 64 levels, so the
//! output grows with the length of the input and not with the square of its
//! depth: the formatters of `main` made a gigabyte of a 64 KB run of braces.

use logic_formatter::{css, html, js};

const DEEP: usize = 70;
const LEVELS: usize = 64;

/// The leading whitespace of each line, in bytes.
fn indents(out: &str, whitespace: char) -> Vec<usize> {
    out.lines()
        .map(|line| line.len() - line.trim_start_matches(whitespace).len())
        .collect()
}

/// The openers go in a level each, the closers back out, and none passes `LEVELS`.
fn profile(width: usize, first: usize) -> Vec<usize> {
    let opening = (0..DEEP).map(|depth| first + width * depth.min(LEVELS));
    let closing = (0..DEEP).rev().map(|depth| width * depth.min(LEVELS));
    opening.chain(closing).collect()
}

#[test]
fn css_stops_indenting_at_sixty_four_levels() {
    let input = format!("{}{}", "a{".repeat(DEEP), "}".repeat(DEEP));
    assert_eq!(indents(&css::format(&input, 2, false), ' '), profile(2, 0));
    assert_eq!(indents(&css::format(&input, 4, false), ' '), profile(4, 0));
    assert_eq!(indents(&css::format(&input, 2, true), '\t'), profile(1, 0));
}

#[test]
fn html_stops_indenting_at_sixty_four_levels() {
    let input = format!("{}{}", "<div>".repeat(DEEP), "</div>".repeat(DEEP));
    assert_eq!(indents(&html::format(&input, 2, false), ' '), profile(2, 0));
    assert_eq!(indents(&html::format(&input, 2, true), '\t'), profile(1, 0));
}

#[test]
fn javascript_stops_indenting_at_sixty_four_levels() {
    let input = format!("{}{}", "{".repeat(DEEP), "}".repeat(DEEP));
    // Each `{` follows a space the formatter puts before it.
    assert_eq!(indents(&js::format(&input, 2, false), ' '), profile(2, 1));
    assert_eq!(indents(&js::format(&input, 2, true), '\t'), profile(1, 0));
}

#[test]
fn indentation_below_the_limit_is_what_it_was() {
    let input = format!("{}{}", "a{".repeat(LEVELS), "}".repeat(LEVELS));
    let expected: Vec<usize> = (0..LEVELS)
        .chain((0..LEVELS).rev())
        .map(|d| 2 * d)
        .collect();
    assert_eq!(indents(&css::format(&input, 2, false), ' '), expected);
}
