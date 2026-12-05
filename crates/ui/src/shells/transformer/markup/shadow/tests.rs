//! The stylesheet of the shadow root. What the markup does inside it is checked
//! in the browser.

use super::*;

/// A rule is `:host`, which the page's own rules for the host win over, or
/// inside `:where()`, which has no specificity, so a `<style>` in the markup
/// wins over it.
#[test]
fn every_rule_but_the_hosts_has_no_specificity() {
    let rules: Vec<&str> = RULES
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect();
    assert!(rules.len() > 20, "{} rules", rules.len());
    for rule in rules {
        assert!(
            rule.starts_with(":host {") || rule.starts_with(":where("),
            "{rule}"
        );
    }
}

/// The sheet is part of the program, and holds no way to reach out: a rule
/// that fetched would fetch for every pane.
#[test]
fn the_sheet_fetches_nothing() {
    for needle in ["@import", "url(", "@font-face", "expression("] {
        assert!(!RULES.contains(needle), "{needle}");
    }
}

/// `main`'s `[&_svg]:mx-auto [&_svg]:h-auto [&_svg]:max-w-full`, and
/// Tailwind's base rule that makes an SVG a block.
#[test]
fn a_lone_svg_is_scaled_down_to_the_pane() {
    assert!(RULES.contains(":where(svg) { margin-inline: auto; height: auto; max-width: 100% }"));
    assert!(RULES.contains(":where(svg, img, video, canvas) { display: block"));
}
