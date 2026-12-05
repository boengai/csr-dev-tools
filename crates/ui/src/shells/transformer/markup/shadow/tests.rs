//! The stylesheet of the shadow root. What the markup does inside it is checked
//! in the browser.

use super::*;

/// The sheet's rules, with the lines of its one layer taken off.
fn layered_rules() -> Vec<&'static str> {
    let lines: Vec<&str> = RULES
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect();
    let (open, rest) = lines.split_first().expect("the sheet is not empty");
    let (close, rules) = rest.split_last().expect("the sheet has rules");
    assert_eq!(*open, "@layer csr-pane-defaults {");
    assert_eq!(*close, "}");
    rules.to_vec()
}

/// Every rule is in the layer, so a `<style>` in the markup, which is in none,
/// wins over it on any specificity and in either order. The layer is the whole
/// sheet: a rule outside it would not lose to a pasted one on a tie.
#[test]
fn every_rule_is_in_the_one_layer() {
    assert_eq!(RULES.matches("@layer").count(), 1);
    assert!(RULES.trim_start().starts_with("@layer csr-pane-defaults {"));
    assert!(RULES.trim_end().ends_with('}'));
    let rules = layered_rules();
    assert!(rules.len() > 20, "{} rules", rules.len());
    for rule in rules {
        assert!(
            !rule.contains("@layer") && !rule.contains("!important"),
            "{rule}"
        );
    }
}

/// A rule is `:host`, which the page's own rules for the host win over, or
/// inside `:where()`, which has no specificity, so the defaults tie with each
/// other and not with a pasted rule.
#[test]
fn every_rule_but_the_hosts_has_no_specificity() {
    for rule in layered_rules() {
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
    for needle in ["@import", "url(", "@font-face", "expression(", "<style"] {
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
