//! The list's distance from the edges of the screen.

use super::*;

/// What the list's classes are, as drawn.
fn list_classes() -> String {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            Toaster {}
        }
    });
    let edits = dom.rebuild_to_vec().edits;
    edits
        .iter()
        .find_map(|edit| match edit {
            Mutation::SetAttribute {
                name: "class",
                value: AttributeValue::Text(class),
                ..
            } if class.contains("fixed") => Some(class.clone()),
            _ => None,
        })
        .expect("the list")
}

/// The list reaches both sides of the screen, so on each it keeps its 0.5rem and adds the
/// safe-area inset, which is 0 on a screen with no cutout.
#[test]
fn the_list_keeps_its_toasts_clear_of_a_display_cutout() {
    let list = list_classes();
    for wanted in [
        "pr-[calc(env(safe-area-inset-right)+0.5rem)]",
        "pl-[calc(env(safe-area-inset-left)+0.5rem)]",
    ] {
        assert!(
            list.split_whitespace().any(|class| class == wanted),
            "no {wanted} in {list}"
        );
    }
}

/// At the top the list starts where the header ends: its margin is the header's height, which
/// holds the top inset already, and its padding is the 0.5rem gap (`p-2`) alone. An inset in the
/// padding as well would count it twice.
#[test]
fn the_list_starts_below_the_header_and_counts_the_top_inset_once() {
    let list = list_classes();
    let classes: Vec<&str> = list.split_whitespace().collect();
    assert!(
        classes.contains(&"mt-(--header-height)"),
        "no margin of the header's height in {list}"
    );
    assert!(classes.contains(&"p-2"), "no 0.5rem padding in {list}");
    assert!(
        !classes.iter().any(|class| class.starts_with("pt-")),
        "a padding of its own at the top in {list}"
    );
}

/// The header's height is defined once, in the theme, as its 3rem plus the top inset, and
/// `--header-height` is not defined anywhere else.
#[test]
fn the_header_height_is_the_one_variable_the_header_and_the_list_share() {
    let theme = include_str!("../../../../theme.css");
    let definitions: Vec<&str> = theme
        .lines()
        .map(str::trim)
        .filter(|line| line.starts_with("--header-height:"))
        .collect();
    assert_eq!(
        definitions,
        ["--header-height: calc(3rem + var(--safe-area-inset-top));"]
    );
}
