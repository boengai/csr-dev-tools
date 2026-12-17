//! The list's distance from the edges of the screen.

use super::*;

/// The list reaches the top and both sides of the screen, so on each it keeps
/// its 0.5rem and adds the safe-area inset, which is 0 on a screen with no cutout.
#[test]
fn the_list_keeps_its_toasts_clear_of_a_display_cutout() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            Toaster {}
        }
    });
    let edits = dom.rebuild_to_vec().edits;
    let list = edits
        .iter()
        .find_map(|edit| match edit {
            Mutation::SetAttribute {
                name: "class",
                value: AttributeValue::Text(class),
                ..
            } if class.contains("fixed") => Some(class),
            _ => None,
        })
        .expect("the list");
    for wanted in [
        "pt-[calc(var(--safe-area-inset-top)+0.5rem)]",
        "pr-[calc(env(safe-area-inset-right)+0.5rem)]",
        "pl-[calc(env(safe-area-inset-left)+0.5rem)]",
    ] {
        assert!(
            list.split_whitespace().any(|class| class == wanted),
            "no {wanted} in {list}"
        );
    }
}
