//! The elements left out for being too deep, whose closing tags are to come.

use std::collections::HashMap;

/// The elements whose content `html_to_markdown` does not render. Past the depth
/// limit they cannot be kept to be dropped there, so they are dropped here.
const HIDDEN_ELEMENTS: &[&str] = &["script", "style", "noscript"];

/// What follows the closing tag of `tag` in `rest`, or nothing. What is between
/// is raw text, not read as tags.
pub(super) fn after_closing_tag<'a>(rest: &'a str, tag: &str) -> &'a str {
    let mut at = rest;
    while let Some((_, after)) = at.split_once("</") {
        let named = after
            .get(..tag.len())
            .is_some_and(|name| name.eq_ignore_ascii_case(tag));
        let ends = after
            .get(tag.len()..)
            .and_then(|following| following.chars().next())
            .is_none_or(|c| c == '>' || c.is_ascii_whitespace());
        if named && ends {
            return super::after_tag_end(after);
        }
        at = after;
    }
    ""
}

/// Is the content of `tag` not rendered?
pub(super) fn is_hidden(tag: &str) -> bool {
    HIDDEN_ELEMENTS.contains(&tag)
}

/// The elements left out, the innermost last, and how many there are of each
/// name.
#[derive(Default)]
pub(super) struct LeftOut {
    names: Vec<String>,
    counts: HashMap<String, usize>,
}

impl LeftOut {
    pub(super) fn push(&mut self, name: String) {
        *self.counts.entry(name.clone()).or_insert(0) += 1;
        self.names.push(name);
    }

    /// A closing tag for `name` ends the innermost left-out element of that
    /// name, and with it the ones inside it that were not closed. Returns
    /// whether there was one: a closing tag for anything else is not theirs.
    pub(super) fn close(&mut self, name: &str) -> bool {
        if self.counts.get(name).is_none_or(|count| *count == 0) {
            return false;
        }
        while let Some(open) = self.names.pop() {
            if let Some(count) = self.counts.get_mut(&open) {
                *count = count.saturating_sub(1);
            }
            if open == name {
                break;
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_closing_tag_ends_the_innermost_element_of_its_name() {
        let mut left_out = LeftOut::default();
        for name in ["div", "ul", "li"] {
            left_out.push(name.into());
        }
        assert!(!left_out.close("p"));
        assert!(left_out.close("ul"));
        assert!(left_out.close("div"));
        assert!(!left_out.close("li"));
        assert!(!left_out.close("div"));
    }

    #[test]
    fn the_closing_tag_of_a_name_is_found_in_any_case() {
        assert_eq!(after_closing_tag("a < b </p> </SCRIPT >z", "script"), "z");
        assert_eq!(after_closing_tag("x</scripts>y</script", "script"), "");
        assert_eq!(after_closing_tag("x</script", "script"), "");
        assert_eq!(after_closing_tag("none", "script"), "");
    }

    #[test]
    fn only_script_style_and_noscript_are_hidden() {
        assert!(["script", "style", "noscript"].into_iter().all(is_hidden));
        assert!(!is_hidden("div"));
    }
}
