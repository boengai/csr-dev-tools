//! Where the list is drawn: in the top layer while a modal hosts it.

use super::*;

/// What the `popover` attribute of the list is in `edits`.
fn popovers(edits: &[Mutation]) -> Vec<AttributeValue> {
    edits
        .iter()
        .filter_map(|edit| match edit {
            Mutation::SetAttribute {
                name: "popover",
                value,
                ..
            } => Some(value.clone()),
            _ => None,
        })
        .collect()
}

/// A dialog fades, scales and shifts as it opens and closes, and a descendant
/// goes with it, a `fixed` one too (#348). The top layer is drawn as if it were
/// a child of the root, so the list is in it while a modal hosts it. `main`'s
/// toast stays solid and still through both.
#[test]
fn the_list_in_a_modal_is_in_the_top_layer_and_on_the_page_it_is_not() {
    let mut page = VirtualDom::new(|| {
        rsx! {
            Toaster {}
        }
    });
    let edits = page.rebuild_to_vec().edits;
    assert!(
        !popovers(&edits).contains(&AttributeValue::Text("manual".to_owned())),
        "on the page: {edits:?}"
    );

    let (_dom, _owner, _browser, edits) = open_dialog_drawing();
    assert_eq!(
        popovers(&edits),
        [AttributeValue::Text("manual".to_owned())],
        "in a modal"
    );
}
