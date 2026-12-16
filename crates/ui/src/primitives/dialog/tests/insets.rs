//! A dialog's distance from the sides of a screen with a display cutout.

use super::*;
use crate::test_support::templates::Templates;

fn drawn(size: DialogSize) -> Templates {
    let mut dom = VirtualDom::new_with_props(Sized, SizedProps { size });
    let mut found = Templates::default();
    dom.rebuild(&mut found);
    for _ in 0..3 {
        dom.render_immediate(&mut found);
    }
    found
}

#[component]
fn Sized(size: DialogSize) -> Element {
    rsx! {
        Dialog {
            open: true,
            title: "Settings",
            size,
            on_close_request: move |()| {},
            "the body"
        }
    }
}

/// A dialog that floats is as wide as the screen less a margin on both sides, the
/// larger inset of the two, so it stays centred and clear of a landscape cutout.
#[test]
fn a_floating_dialog_is_narrower_than_the_screen_by_the_cutout() {
    for (size, wanted) in [
        (
            DialogSize::Fit,
            "max-w-[min(90dvw,calc(100dvw-2*max(env(safe-area-inset-left),env(safe-area-inset-right))))]",
        ),
        (
            DialogSize::Small,
            "max-w-[min(90dvw,calc(100dvw-2*max(env(safe-area-inset-left),env(safe-area-inset-right))))]",
        ),
        (
            DialogSize::Screen,
            "tablet:w-[min(95dvw,calc(100dvw-2*max(env(safe-area-inset-left),env(safe-area-inset-right))))]",
        ),
    ] {
        assert!(
            size.class().split_whitespace().any(|class| class == wanted),
            "no {wanted} in {}",
            size.class()
        );
    }
}

/// On a phone the whole-screen dialog's content is padded by the inset, the larger
/// of it and the 1rem it had, in its title row and its body. Its background still
/// reaches the edges, and a dialog that floats adds no padding.
#[test]
fn the_whole_screen_dialog_pads_its_content_by_the_cutout() {
    let found = drawn(DialogSize::Screen);
    for wanted in [
        "max-tablet:pl-[max(1rem,env(safe-area-inset-left))]",
        "max-tablet:pr-[max(1rem,env(safe-area-inset-right))]",
    ] {
        assert!(found.has_class(wanted), "no {wanted}: {:?}", found.set);
    }
    for size in [DialogSize::Fit, DialogSize::Small] {
        assert_eq!(size.edge_class(), "");
    }
}
