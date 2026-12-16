//! The drawer's distance from the sides of a screen with a display cutout.

use super::*;

/// The panel reaches the left edge, so its navigation starts after the inset; on
/// a phone it reaches the right edge too. A screen with no cutout has no inset.
#[test]
fn the_navigation_starts_after_the_cutout() {
    let world = World::default();
    world.open.set(true);
    let mut dom = VirtualDom::new(owner).with_root_context(world);
    let mut found = Templates::default();
    dom.rebuild(&mut found);
    for _ in 0..3 {
        dom.render_immediate(&mut found);
    }
    for wanted in [
        "pl-[env(safe-area-inset-left)]",
        "max-tablet:pr-[env(safe-area-inset-right)]",
    ] {
        assert!(
            found.has_class(wanted),
            "no {wanted}: {:?}",
            found.attributes
        );
    }
}
