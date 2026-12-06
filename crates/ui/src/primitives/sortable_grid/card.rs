//! A card of the grid, and the part of it that a person takes hold of.

use dioxus::logger::tracing::warn;
use dioxus::prelude::*;
use platform::ElementRef;

use super::grid::Grid;

/// Which card a handle is on.
#[derive(Clone)]
struct CardId(String);

/// A card of a [`SortableGrid`](super::SortableGrid): the box around one item,
/// with a hover-only badge that removes it. Its picture is a [`SortableHandle`]
/// among `children`.
///
/// It must be inside a [`SortableGrid`](super::SortableGrid), as a handle must be
/// inside a card.
///
/// `id` is the id of the item it stands for, and must not change while the card
/// is on the page: key the card by it. Give `remove_label` with `on_remove`,
/// for it names the badge. It takes no class (ADR-0034 §5).
///
/// ```compile_fail
/// # use dioxus::prelude::*;
/// # use ui::primitives::sortable_grid::SortableCard;
/// fn card() -> Element {
///     rsx! {
///         SortableCard { id: "a", class: "unstyled" }
///     }
/// }
/// ```
#[component]
pub fn SortableCard(
    id: String,
    #[props(default)] on_remove: Option<EventHandler<()>>,
    #[props(default)] remove_label: String,
    children: Element,
) -> Element {
    let grid = use_context::<Grid>();
    use_context_provider(|| CardId(id.clone()));
    use_drop({
        let id = id.clone();
        move || grid.forget(&id)
    });
    let motion = grid.motion(&id);
    let moving = match motion {
        None => "",
        Some(motion) if motion.held && motion.by_pointer => "z-10 opacity-40",
        Some(motion) if motion.held => "z-10 opacity-40 transition-transform duration-250",
        Some(_) => "transition-transform duration-250",
    };
    let transform = motion.map(|motion| {
        let (x, y) = motion.offset;
        format!("translate3d({x}px, {y}px, 0)")
    });
    rsx! {
        div {
            class: "group relative flex w-32 flex-col gap-2 rounded-lg border border-gray-800 bg-gray-950 p-2 {moving}",
            transform,
            onmounted: move |event| grid.register(&id, event.data()),
            {children}
            if let Some(on_remove) = on_remove {
                // A raw button: a 24 px circle shown on hover and focus only, which
                // the common Button, with its minimum height and always-shown
                // children, cannot be.
                button {
                    class: "hover:bg-red-600 absolute -top-2 -right-2 grid h-6 w-6 place-items-center rounded-full bg-gray-800 text-gray-300 opacity-0 transition-opacity group-focus-within:opacity-100 group-hover:opacity-100 hover:text-white focus-visible:opacity-100",
                    r#type: "button",
                    "aria-label": remove_label,
                    onclick: move |_| on_remove.call(()),
                    "×"
                }
            }
        }
    }
}

/// The part of a card that is taken hold of, with the item's picture in it. It
/// is a focusable `button` that says it is `sortable`: Space or Enter picks it up, and a
/// pointer drags it.
#[component]
pub fn SortableHandle(children: Element) -> Element {
    let grid = use_context::<Grid>();
    let CardId(id) = use_context::<CardId>();
    let mut handle = use_signal(|| None::<ElementRef>);
    let focus_id = id.clone();
    use_effect(move || {
        if grid.refocus.read().as_deref() == Some(&focus_id) {
            let mut refocus = grid.refocus;
            refocus.set(None);
            if let Some(handle) = handle.peek().as_ref()
                && let Err(error) = platform::focus::focus(handle)
            {
                warn!("the sortable grid could not focus the moved card: {error}");
            }
        }
    });
    let held = grid.holds(&id);
    let (down, key) = (id.clone(), id);
    rsx! {
        div {
            class: "aspect-square cursor-grab overflow-hidden rounded bg-gray-900 select-none",
            role: "button",
            tabindex: "0",
            "aria-roledescription": "sortable",
            "aria-describedby": grid.instructions_id(),
            "aria-disabled": "false",
            "aria-pressed": held.then_some("true"),
            onmounted: move |event| handle.set(ElementRef::from_mounted(&event).ok()),
            onpointerdown: move |event| grid.press(&down, &event, handle.peek().as_ref()),
            onpointermove: move |event| grid.moved(&event),
            onpointerup: move |event| grid.released(&event, false),
            onpointercancel: move |event| grid.released(&event, true),
            onkeydown: move |event| grid.key(&key, &event),
            onblur: move |_| grid.blurred(),
            // The browser would take a dragged picture for its own drag and drop,
            // and end the pointer's events.
            ondragstart: move |event| event.prevent_default(),
            {children}
        }
    }
}
