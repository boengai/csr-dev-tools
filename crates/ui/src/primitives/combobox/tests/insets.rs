//! The palette's distance from the bottom of a screen with a home indicator.

use super::*;
use crate::primitives::combobox::CommandPalette;
use crate::test_support::templates::Templates;

#[component]
fn Open() -> Element {
    rsx! {
        CommandPalette {
            open: true,
            items: search::ITEMS.to_vec(),
            on_pick: move |_| {},
            on_close_request: move |()| {},
        }
    }
}

/// With a bottom inset the palette ends above it, at `80dvh - 0.5rem - inset`, and
/// with none it keeps the 100000px that `max-h-none` stands for. The cap is written
/// with `max()` and not with `sign()`, which Safari before 18.2 and Chrome before 125
/// drop the rule for, leaving the palette under the home indicator.
#[test]
fn the_palette_ends_above_the_bottom_inset_in_a_browser_without_sign() {
    let mut dom = VirtualDom::new(Open);
    let mut found = Templates::default();
    dom.rebuild(&mut found);
    for _ in 0..3 {
        dom.render_immediate(&mut found);
    }
    let wanted = "max-h-[max(80dvh-0.5rem-env(safe-area-inset-bottom),100000px-100000*env(safe-area-inset-bottom))]";
    assert!(
        found.has_class(wanted),
        "no {wanted}: {:?}",
        found.attributes
    );
    let drawn = format!("{:?}{:?}", found.attributes, found.set);
    assert!(!drawn.contains("sign("), "{drawn}");
}
